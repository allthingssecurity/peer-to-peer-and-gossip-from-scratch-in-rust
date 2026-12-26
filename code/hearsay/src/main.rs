//! `hearsay`: a village notice board without a server.
#![allow(dead_code)] // some parts are waiting for a later chapter
mod post;

fn main() {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = words.iter().map(|w| w.as_str()).collect();
    match words[..] {
        [] => println!("hearsay {}", env!("CARGO_PKG_VERSION")),
        ["listen", port] => stop_on(post::listen(port)),
        ["say", port, text] => match post::say(port, text, 1) {
            Ok(true) => println!("it has arrived"),
            Ok(false) => println!("no answer"),
            Err(error) => stop_on(Err(error)),
        },
        _ => {
            println!("I don't know this command. The chapters show how");
            println!("each one is written.");
        }
    }
}

fn stop_on(result: std::io::Result<()>) {
    if let Err(error) = result {
        eprintln!("this didn't work: {error}");
        std::process::exit(1);
    }
}
