// TODO: Do somewhat proper logging.

use std::{fs::OpenOptions, io::Write};

use expanduser::expanduser;
use niri_ipc::{Event, Request, Response, socket::Socket};

const FULLSCREEN_MONITOR_WIDTH: u16 = 5120;

const NIRI_MONITOR_INCLUDE_PATH: &'static str = "~/.config/niri/subconfig/monitor/include.kdl";
const NIRI_MONITOR_FULLSCREEN: &'static str = "fullscreen.kdl";
const NIRI_MONITOR_PBP: &'static str = "pbp.kdl";

#[derive(Debug, PartialEq)]
enum Mode {
    Fullscreen,
    PbP,
}

impl Mode {
    fn get_conf_file(&self) -> &'static str {
        match self {
            Mode::Fullscreen => NIRI_MONITOR_FULLSCREEN,
            Mode::PbP => NIRI_MONITOR_PBP,
        }
    }
}

macro_rules! request {
    ($sock: expr, $request: expr $(,)?) => {
        match $sock.send($request) {
            Ok(Ok(response)) => response,
            Ok(Err(response)) => panic!("Internal niri error: {}", response),
            Err(_) => panic!("Failed to communicate with niri!"),
        }
    };
}

fn set_mode(mode: &Mode) {
    let path = expanduser(NIRI_MONITOR_INCLUDE_PATH).expect("Failed to expand config path.");

    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(path)
        .expect("Failed to open monitor config file.");

    file.write(format!("include \"{}\"", mode.get_conf_file()).as_bytes())
        .expect("Failed to write to monitor config file.");
}

fn get_mode(socket: &mut Socket) -> Mode {
    let is_fullscreen = match request!(socket, Request::Outputs) {
        Response::Outputs(outputs) => outputs.values().into_iter().any(|o| {
            o.modes
                .iter()
                .any(|m| m.is_preferred && m.width == FULLSCREEN_MONITOR_WIDTH)
        }),
        _ => unreachable!(),
    };

    if is_fullscreen {
        Mode::Fullscreen
    } else {
        Mode::PbP
    }
}

fn main() {
    let mut mode: Option<Mode> = None;

    let mut event_socket = Socket::connect().expect("Failed to open socket.");
    let mut msg_socket = Socket::connect().expect("Failed to open socket.");

    request!(event_socket, Request::EventStream);
    let mut read_event = event_socket.read_events();

    loop {
        match read_event() {
            // NOTE: We're guaranteed to get one WorkspacesChanged event immediately upon
            //       subscribing to the EventStream; use this to set the initial config.
            Ok(Event::WorkspacesChanged { workspaces }) => {
                // Ensure all workspaces currently have an active output;
                // both monitors are briefly disabled while switching modes.
                if workspaces.iter().any(|w| w.output.is_none()) {
                    println!("Skipping update with unset outputs...");
                    continue;
                };

                // Check if mode was changed.
                let new_mode = get_mode(&mut msg_socket);
                match mode {
                    Some(ref m) if m == &new_mode => {
                        println!("Skipping update without mode change ({:?})...", m);
                        continue;
                    }
                    _ => {
                        // Either initial run (mode == None) or mode change.
                        set_mode(&new_mode);
                        mode = Some(new_mode);
                    }
                };
            }
            Err(error) => {
                println!("{:?}", error);
                continue;
            }
            _ => {}
        }
    }
}
