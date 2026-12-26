//! `hearsay`: a village notice board without a server.
#![allow(dead_code)] // some parts are waiting for a later chapter
mod board;
mod dice;
mod post;
mod rumour;

use board::{Board, Card};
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
        ["many", members, "tell", tell, "for", rounds, "lose", lose] => {
            many(from(members), from(tell), from(rounds), from(lose));
        }
        ["compare", members, "lose", lose] => {
            compare(from(members), from(lose))
        }
        ["board"] => two_boards(),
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

/// The same rumour in 200 villages.
fn many(members: usize, tell: usize, rounds: usize, lose: usize) {
    let (mut complete, mut missed, mut letters) = (0, 0, 0);
    for seed in 1..=200 {
        let mut village = Village::new(members, rounds, lose, seed);
        while village.left.iter().any(|left| *left > 0) {
            village.tell(tell, rounds);
        }
        complete += (village.count() == members) as usize;
        missed += members - village.count();
        letters += village.letters;
    }
    println!("everybody knew in {complete} of 200 villages");
    println!("missed on average: {:.2}", missed as f64 / 200.0);
    println!("letters on average: {}", letters / 200);
}

fn compare(members: usize, lose: usize) {
    let mut village = Village::new(members, 0, lose, 1);
    let mut round = 0;
    println!("round  who know");
    while village.count() < members {
        village.compare();
        round += 1;
        println!("{round:5}  {}", village.count());
    }
}

fn two_boards() {
    let show = |who: &str, board: &Board| {
        println!("{who}");
        board.show().iter().for_each(|line| println!("  {line}"));
    };
    let (mut ben, mut you) = (Board::default(), Board::default());
    ben.write("Bread", Some("on Friday"));
    ben.write("Glove", Some("found at the well"));
    ben.compare(&mut you);
    ben.write("Bread", Some("on Saturday"));
    ben.write("Glove", None);
    you.write("Fair", Some("on Sunday"));
    show("Ben, before", &ben);
    show("you, before", &you);
    ben.compare(&mut you);
    show("Ben, afterwards", &ben);
    show("you, afterwards", &you);
    let glove: &Card = &you.cards["Glove"];
    println!(
        "your note about the glove: number {}, taken down",
        glove.number
    );
}
