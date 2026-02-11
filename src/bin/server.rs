use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
};

fn handle_client(mut stream: TcpStream) {
    let mut buffer = [0; 512];

    match stream.read(&mut buffer) {
        Ok(size) => {
            let received = String::from_utf8_lossy(&buffer[..size]);
            println!("受信 : {}", received);

            let response = format!("サーバーが受信しました : {}", received);
            stream.write(response.as_bytes()).unwrap();
            stream.flush().unwrap();
        }
        Err(e) => {
            eprintln!("エラー : {}", e);
        }
    }
}

fn main() {
    let listner = TcpListener::bind("127.0.0.1:8080").unwrap();
    println!("サーバー起動 : 127.0.0.1:8080 で待機中");

    for stream in listner.incoming() {
        match stream {
            Ok(stream) => {
                println!("新しい接続 : {}", stream.peer_addr().unwrap());
                handle_client(stream);
            }
            Err(e) => {
                eprintln!("接続エラー : {}", e);
            }
        }
    }
}
