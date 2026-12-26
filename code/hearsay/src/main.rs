//! `hearsay`: a village notice board without a server.
mod board;
mod crew;
mod dice;
mod finder;
mod letter;
mod member;
mod net;
mod post;
mod pretend;
mod purse;
mod router;
mod rumour;
mod seal;
mod sha256;
mod watch;

use board::{Board, Card};
use crew::State;
use dice::Dice;
use finder::Valley;
use pretend::{Addr, house};
use rumour::Village;
use watch::Watch;

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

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
        ["watch"] => switched_off(),
        ["watch", "lose", lose, "helpers", helpers] => {
            alarms(from(lose), from(helpers));
        }
        ["find", members] => find(from(members), 0),
        ["find", members, "off", off] => find(from(members), from(off)),
        ["router"] => meet([false, false]),
        ["router", "strict"] => meet([true, true]),
        ["seal"] => seals(),
        ["village", members] => stop_on(net::village(from(members).max(4))),
        ["join", at] => stop_on(net::join(addr(at), None, None)),
        ["join", at, other] => {
            stop_on(net::join(addr(at), Some(addr(other)), None));
        }
        ["join", at, other, "as", me] => {
            stop_on(net::join(addr(at), Some(addr(other)), Some(addr(me))));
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

/// `7001` is short for port 7001 on this computer.
fn addr(word: &str) -> Addr {
    let long = match word.contains(':') {
        true => word.to_string(),
        false => format!("127.0.0.1:{word}"),
    };
    long.parse().unwrap_or_else(|_| {
        eprintln!("{word} is not an address");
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

/// Member 7 is switched off, and later on again.
fn switched_off() {
    let mut watch = Watch::new(20, 0, 3, 1);
    watch.run(20_000);
    println!("20.0  member 7 is switched off");
    watch.off[7] = true;
    watch.run(60_000);
    let line = |watch: &Watch, state, from, what| {
        let times = watch.noted(7, state, from);
        let seconds = |time: Option<&u64>| *time.unwrap() as f64 / 1000.0;
        let (first, last) = (times.iter().min(), times.iter().max());
        println!("{:.1}  the first one notes: {what}", seconds(first));
        println!("{:.1}  the last one notes: {what}", seconds(last));
    };
    line(&watch, State::Doubted, 20_000, "doubted");
    line(&watch, State::Gone, 20_000, "gone");
    println!("60.0  member 7 is switched on");
    watch.off[7] = false;
    watch.run(100_000);
    line(&watch, State::Here, 60_000, "here");
}

/// An hour in which nobody is switched off. Each alarm is a false one.
fn alarms(lose: usize, helpers: usize) {
    let mut watch = Watch::new(20, lose, helpers, 1);
    watch.run(3_600_000);
    let (mut doubts, mut gone) = (0, 0);
    for who in 0..20 {
        let mut notes: Vec<(u32, State)> = vec![];
        for crew in &watch.crews {
            let about = crew.diary.iter().filter(|(_, n)| n.who == house(who));
            notes.extend(about.map(|(_, n)| (n.count, n.state)));
        }
        notes.sort_by(|a, b| a.partial_cmp(b).unwrap());
        notes.dedup();
        doubts += notes.iter().filter(|n| n.1 == State::Doubted).count();
        gone += notes.iter().filter(|n| n.1 == State::Gone).count();
    }
    println!("checks:  {}", 3600 * 20);
    println!("doubted: {doubts}");
    println!("gone:    {gone}");
}

fn find(members: usize, off: usize) {
    let mut dice = Dice(1);
    let mut valley = Valley::new(members, &mut dice);
    let book: usize = valley.books.iter().map(|book| book.len()).sum();
    println!("names in each book: {}", book / members);
    for place in &mut valley.off {
        *place = dice.percent(off);
    }
    let (mut all, mut found, mut most, mut photos) = (0, 0, 0, 0);
    for search in 0..1000 {
        let on =
            |m: &u64| !valley.off[valley.members.binary_search(m).unwrap()];
        let start = loop {
            let member = valley.members[dice.below(members)];
            if on(&member) {
                break member;
            }
        };
        let wanted = dice.roll();
        // The photo was given to the three nearest, before anybody left.
        let keepers = valley.keepers(wanted);
        let (nearest, asked) = valley.find(start, wanted);
        let has = |a: &(u64, bool)| a.1 && keepers.contains(&a.0);
        photos += asked.iter().any(has) as usize;
        if search == 0 && off == 0 {
            println!("wanted     {wanted:016x}");
            let mut best = u64::MAX;
            for (member, _) in &asked {
                let away = finder::distance(*member, wanted);
                if away < best {
                    println!("ask        {member:016x}");
                    best = away;
                }
            }
        }
        all += asked.len();
        most = most.max(asked.len());
        found += (nearest == valley.nearest(wanted)) as usize;
    }
    println!("nearest member found: {found} of 1000");
    println!("photo found: {photos} of 1000");
    println!(
        "asked on average: {:.1}, at most: {most}",
        all as f64 / 1000.0
    );
}

fn meet(strict: [bool; 2]) {
    let met = router::meet(strict, |line| println!("{line}"));
    println!(
        "{}",
        if met {
            "you have met"
        } else {
            "you have not met"
        }
    );
}

fn seals() {
    let keys = seal::Keys::new([7; 32]);
    let mut card = Card {
        title: format!("{}: Bread", keys.name()),
        number: 1,
        text: Some("on Saturday".to_string()),
        seal: vec![],
    };
    keys.seal(&mut card);
    println!("Ben's name: {}", keys.name());
    println!("the seal has {} bytes", card.seal.len());
    println!("the card as it was: {}", verdict(&card));
    card.text = Some("on Sunday".to_string());
    println!("with another day:   {}", verdict(&card));
}

fn verdict(card: &Card) -> &'static str {
    if seal::fits(card) {
        "it fits"
    } else {
        "refused"
    }
}
