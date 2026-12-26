# Peer-to-Peer and Gossip Protocols from Scratch in Rust: the code

This is the code for the book **Peer-to-Peer and Gossip Protocols from Scratch in Rust: Build a notice board that belongs to everybody and runs on no server**, by Shashank Mohan Jain.

The program is called **hearsay**. It is a village notice board that hangs in every house at once. New cards spread by gossip, houses compare notes now and then, everybody keeps an eye on the others, and each card has a seal that only its owner can make. You can switch off half of the village, and the board is still there.

hearsay uses only the Rust standard library. **It is for learning. Please don't let anybody depend on it.** For that, take a library that many people have checked.

## Try it

You need git and Rust from [rustup](https://rustup.rs). The program was tested on macOS on an Apple M-series Mac, and once, in a slightly earlier state, on four small Linux machines in London, America, Mumbai and Sydney.

```
git clone https://github.com/allthingssecurity/peer-to-peer-and-gossip-from-scratch-in-rust.git
cd peer-to-peer-and-gossip-from-scratch-in-rust/code
cargo run -q -- village 30
```

| Command | What you see |
|---|---|
| `listen 7001` and `say 7001 "Bread on Saturday"` | two programs that say hello |
| `rumour 1000` | a rumour in a village of a thousand houses |
| `rumour 1000 tell 3 for 3 lose 20` | the same with a rule, and with lost letters |
| `many 1000 tell 3 for 3 lose 0` | two hundred villages: how often is somebody left out? |
| `compare 1000 lose 50` | comparing notes, while half of all letters are lost |
| `board` | two boards that disagree, and then agree |
| `watch` | a house goes dark, and the others notice |
| `find 100000` | finding one thing among a hundred thousand houses |
| `router` | two people meet, each behind a door that opens only outwards |
| `seal` | a sealed card, and a changed one |
| `village 30` | the whole board, with thirty members on your computer |
| `join 7001`, then `join 7002 7001` | you move in yourself |

## One tag for each chapter

`git checkout ch05` gives the code as it stands at the end of chapter 5.

| Tag | Chapter | What is new |
|---|---|---|
| `ch01` | Ben switches off his computer | the program can say its name |
| `ch02` | Two programs say hello | a letter, and an answer |
| `ch03` | Pass it on | the pretend village and the rumour |
| `ch04` | Who missed it? | comparing notes |
| `ch05` | Which one is newer? | cards with numbers, and cards that were taken down |
| `ch06` | Is the house still there? | knocking, helpers and doubt (SWIM) |
| `ch07` | Who has the photo? | the search (Kademlia) |
| `ch08` | The door that opens only outwards | home routers and hole punching |
| `ch09` | Somebody tells lies | SHA-256, seals and purses |
| `ch10` | The board without a server | the letters, the member and the village |

The code has the MIT licence, see `LICENSE`.
