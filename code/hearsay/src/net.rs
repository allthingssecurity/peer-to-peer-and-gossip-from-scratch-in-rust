//! Members with real addresses, on this computer or on others.
use crate::letter::{Letter, read, write};
use crate::member::Member;
use crate::pretend::Addr;
use std::io::{self, BufRead};
use std::net::UdpSocket;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

pub struct House {
    pub member: Mutex<Member>,
    pub on: AtomicBool,
    socket: UdpSocket,
}

impl House {
    /// `known_as` is the address at which the others can reach us.
    pub fn new(at: Addr, known_as: Option<Addr>) -> io::Result<Arc<House>> {
        let socket = UdpSocket::bind(at)?;
        socket.set_read_timeout(Some(Duration::from_millis(20)))?;
        let me = known_as.unwrap_or(socket.local_addr()?);
        let secret = chance()?;
        let seed = u64::from_be_bytes(*secret.first_chunk().unwrap());
        // The dice must not give away anything about the secret.
        let seed = crate::sha256::sha256(&seed.to_be_bytes())[0..8]
            .try_into()
            .map(u64::from_be_bytes)
            .unwrap();
        Ok(Arc::new(House {
            member: Mutex::new(Member::new(me, secret, seed)),
            on: AtomicBool::new(true),
            socket,
        }))
    }

    pub fn member(&self) -> MutexGuard<'_, Member> {
        self.member.lock().unwrap()
    }

    pub fn send(&self, letters: Vec<(Addr, Letter)>) {
        for (to, letter) in letters {
            // A letter that can't be sent is as good as a lost one.
            let _ = self.socket.send_to(&write(&letter), to);
        }
    }

    /// Reads letters and turns the clock, until the program ends.
    pub fn live(&self) {
        let start = Instant::now();
        let mut ticks = 0;
        let mut bytes = [0; 1500];
        loop {
            let got = self.socket.recv_from(&mut bytes);
            let on = self.on.load(Ordering::Relaxed);
            let now = start.elapsed().as_millis() as u64;
            if let (true, Ok((size, from))) = (on, got)
                && let Some(letter) = read(&bytes[..size])
            {
                let answers = self.member().hear(from, letter, now);
                self.send(answers);
            }
            while ticks * 100 <= now {
                if on {
                    let letters = self.member().tick(ticks * 100);
                    self.send(letters);
                }
                ticks += 1;
            }
        }
    }
}

/// 32 bytes that nobody can guess, from the operating system.
fn chance() -> io::Result<[u8; 32]> {
    let mut bytes = [0; 32];
    let mut source = std::fs::File::open("/dev/urandom")?;
    io::Read::read_exact(&mut source, &mut bytes)?;
    Ok(bytes)
}

/// One member, and you at the keyboard.
pub fn join(at: Addr, other: Option<Addr>, me: Option<Addr>) -> io::Result<()> {
    let house = House::new(at, me)?;
    let worker = house.clone();
    std::thread::spawn(move || worker.live());
    house.member().crew.door = other;
    println!("you are {}", &house.member().name()[..8]);
    println!("write: pin TITLE: TEXT, take TITLE, board, who, or quit");
    for line in io::stdin().lock().lines() {
        let line = line?;
        let (word, rest) = line.split_once(' ').unwrap_or((&line, ""));
        let mut member = house.member();
        match word {
            "pin" => match rest.split_once(": ") {
                Some((title, text)) if member.pin(title, Some(text)) => {}
                _ => println!("this card is too long, or has no colon"),
            },
            "take" => drop(member.pin(rest, None)),
            "board" => {
                for card in member.board.show() {
                    println!("  {}{}", &card[..8], &card[32..]);
                }
            }
            "who" => {
                println!("  {} (you)", member.crew.me);
                for other in member.crew.here() {
                    println!("  {other}");
                }
            }
            "quit" => return Ok(()),
            _ => println!("I know pin, take, board, who and quit"),
        }
    }
    Ok(())
}

/// Waits until it is true, and says how long that took.
fn wait(what: &str, mut done: impl FnMut() -> bool) {
    let start = Instant::now();
    while !done() {
        std::thread::sleep(Duration::from_millis(20));
        if start.elapsed() > Duration::from_secs(90) {
            println!("{what}: not after 90 seconds");
            return;
        }
    }
    println!("{what}: {:.1} seconds", start.elapsed().as_secs_f64());
}

/// A whole village on this computer, over the real network.
pub fn village(members: usize) -> io::Result<()> {
    let any: Addr = "127.0.0.1:0".parse().unwrap();
    let houses: io::Result<Vec<Arc<House>>> =
        (0..members).map(|_| House::new(any, None)).collect();
    let houses = houses?;
    let first = houses[0].member().crew.me;
    for house in &houses {
        if house.member().crew.me != first {
            house.member().crew.door = Some(first);
        }
        let worker = house.clone();
        std::thread::spawn(move || worker.live());
    }
    let cards = |houses: &[Arc<House>], count| {
        houses
            .iter()
            .all(|h| h.member().board.show().len() == count)
    };
    let others = |houses: &[Arc<House>], count| {
        houses.iter().all(|h| h.member().crew.here().len() == count)
    };
    let half = members / 2;
    let (away, stay) = houses.split_at(half);
    wait("all know each other", || others(&houses, members - 1));

    houses[1]
        .member()
        .pin("Bread", Some("on Saturday, at the mill"));
    wait("the first card is up everywhere", || cards(&houses, 1));

    println!("half of the village is switched off, with the first house");
    away.iter()
        .for_each(|h| h.on.store(false, Ordering::Relaxed));
    stay[0].member().pin("Found", Some("a red glove"));
    wait("a new card is up in the other half", || cards(stay, 2));
    wait("they have noticed who is gone", || {
        others(stay, stay.len() - 1)
    });

    println!("everybody is switched on again");
    away.iter()
        .for_each(|h| h.on.store(true, Ordering::Relaxed));
    wait("the new card is up everywhere", || cards(&houses, 2));
    wait("all know each other again", || others(&houses, members - 1));
    stay[0].member().pin("Found", None);
    wait("the glove is taken down everywhere", || cards(&houses, 1));
    Ok(())
}
