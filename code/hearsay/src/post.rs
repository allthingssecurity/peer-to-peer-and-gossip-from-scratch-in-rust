//! Two programs that send each other a few bytes.
use std::io;
use std::net::UdpSocket;
use std::time::Duration;

const NOTICE: u8 = 1;
const GOT_IT: u8 = 2;

/// Waits for notices, and answers each one.
pub fn listen(port: &str) -> io::Result<()> {
    let socket = UdpSocket::bind(format!("127.0.0.1:{port}"))?;
    println!("listening on port {port}, stop with Ctrl and C");
    let mut bytes = [0; 1500];
    loop {
        let (size, from) = socket.recv_from(&mut bytes)?;
        if let [NOTICE, number, text @ ..] = &bytes[..size] {
            println!("{}", String::from_utf8_lossy(text));
            socket.send_to(&[GOT_IT, *number], from)?;
        }
    }
}

/// Sends a notice up to three times, until an answer comes back.
pub fn say(port: &str, text: &str, number: u8) -> io::Result<bool> {
    let socket = UdpSocket::bind("127.0.0.1:0")?;
    socket.set_read_timeout(Some(Duration::from_millis(500)))?;
    let letter = [&[NOTICE, number], text.as_bytes()].concat();
    for attempt in 1..=3 {
        println!("sending, attempt {attempt}");
        socket.send_to(&letter, format!("127.0.0.1:{port}"))?;
        let mut bytes = [0; 1500];
        if let Ok((size, _)) = socket.recv_from(&mut bytes)
            && bytes[..size] == [GOT_IT, number]
        {
            return Ok(true);
        }
    }
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_notice_is_answered_and_silence_is_noticed() {
        let there = UdpSocket::bind("127.0.0.1:0").unwrap();
        let port = there.local_addr().unwrap().port().to_string();
        let other = std::thread::spawn(move || {
            let mut bytes = [0; 1500];
            // The first letter gets no answer, as if it had been lost.
            there.recv_from(&mut bytes).unwrap();
            let (size, from) = there.recv_from(&mut bytes).unwrap();
            there.send_to(&[GOT_IT, bytes[1]], from).unwrap();
            bytes[2..size].to_vec()
        });
        assert!(say(&port, "Bread", 9).unwrap());
        assert_eq!(other.join().unwrap(), b"Bread");
        assert!(!say(&port, "Bread", 9).unwrap());
    }
}
