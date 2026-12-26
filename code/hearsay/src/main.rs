//! `hearsay`: a village notice board without a server.
#![allow(dead_code)] // some parts are waiting for a later chapter
mod dice;
mod post;
mod rumour;

use rumour::Village;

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
        ["rumour", members] => rumour(from(members), 1, usize::MAX, 0),
        ["rumour", members, "tell", tell, "for", rounds] => {
            rumour(from(members), from(tell), from(rounds), 0);
        }
        ["rumour", members, "tell", tell, "for", rounds, "lose", lose] => {
            rumour(from(members), from(tell), from(rounds), from(lose));
        }
        _ => {
            println!("I don't know this command. The chapters show how");
            println!("each one is written.");
        }
    }
}

fn from(word: &str) -> usize {
    word.parse().unwrap_or_else(|_| {
        eprintln!("{word} is not a number");
        std::process::exit(1)
    })
}

fn stop_on(result: std::io::Result<()>) {
    if let Err(error) = result {
        eprintln!("this didn't work: {error}");
        std::process::exit(1);
    }
}

fn rumour(members: usize, tell: usize, rounds: usize, lose: usize) {
    let mut village = Village::new(members, rounds, lose, 1);
    let mut round = 0;
    println!("round  who know");
    while village.count() < members && village.left.iter().any(|l| *l > 0) {
        village.tell(tell, rounds);
        round += 1;
        println!("{round:5}  {}", village.count());
    }
    println!("{} letters", village.letters);
}
