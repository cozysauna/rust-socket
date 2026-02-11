use std::{
    io::{Read, Write},
    net::TcpStream,
};

fn main() {
    match TcpStream::connect("127.0.0.1:8080") {
        Ok(mut stream) => {
            println!("接続しました");

            let messge = "Hello, Server";
            stream.write(messge.as_bytes()).unwrap();
            stream.flush().unwrap();

            let mut buffer = [0; 512];
            match stream.read(&mut buffer) {
                Ok(size) => {
                    let response = String::from_utf8_lossy(&buffer[..size]);
                    println!("受信 : {}", response)
                }
                Err(e) => {
                    eprintln!("読み込みエラー : {}", e);
                }
            }
        }
        Err(e) => {
            eprintln!("接続エラー : {}", e);
        }
    }
}
