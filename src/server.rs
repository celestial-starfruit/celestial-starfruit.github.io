use std::{
    fs::{self, File, metadata},
    path::PathBuf,
};
use tiny_http::{Response, Server};

// nix-shell -p unixtools.ifconfig tcpdump
// ifconifg
// sudo tcpdump -i lo
// sudo tcpdump -i wlo1
// hostname -I
// using mdns? when going to example.local, device gets pinged on wifi interface
// avahi-resolve --name cassandra.local

pub fn host_server(docs: &PathBuf) {
    let address = "127.0.0.1:8080";
    // let address = "10.253.102.247:80";
    println!("http://{}", address);

    let server = Server::http(address).unwrap();

    loop {
        let request = match server.recv() {
            Ok(rq) => rq,
            Err(e) => {
                println!("error: {}", e);
                continue;
            }
        };

        let str = request.url().to_owned().clone();
        let mut path = docs.clone().join(str.trim_start_matches("/"));

        if fs::exists(&path).unwrap_or_default()
            && metadata(&path).expect("Could not get metadata").is_dir()
        {
            path.push("index.html");
        }

        if let Ok(file) = File::open(&path) {
            _ = request.respond(Response::from_file(file));
        } else {
            _ = request.respond(Response::from_file(
                File::open(docs.clone().join("404.html")).unwrap(),
            ));
        };
    }
}
