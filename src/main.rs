// Takes command line arguments to configure IP address and port
use std::{env, thread::sleep, time::Duration};
use local_ip_address::local_ip;
use http_server::spawn_server;

// Returns: 
fn parse_arguments() -> (String, u16, String) {
    let mut port: u16 = 80;
    let mut ip: String = local_ip().unwrap().to_string();
    let mut http_root_dir: String = "".to_owned();
    let args: Vec<String> = env::args().collect();
    for arg in &args {
        let key_and_value: Vec<&str> = arg.split(":").collect();
        if key_and_value.len() == 2 {
            match key_and_value[0] {
                "ip" => {
                    ip = key_and_value[1].to_owned();
                },
                "port" => {
                    port = key_and_value[1].parse::<u16>().unwrap();
                },
                "http_root_dir" => {
                    http_root_dir = key_and_value[1].to_owned();
                }
                _ => {}
            }
        }
    }
    (ip, port, http_root_dir)
}

fn main() {
    let (ip, port, http_root_dir) = parse_arguments();
    // HTTP Dir warning
    if http_root_dir.len() == 0 {
        println!("WARNING: HTTP Root Dir is an ampty string meaning this webserver will use the machine's filesystem root")
    }
    println!("Starting HTTP Server at \"{}\" on ip:port {}:{}", &http_root_dir, &ip, port);
    spawn_server(&ip, port, &http_root_dir);
    loop {
        sleep(Duration::from_secs(1));
    }
}