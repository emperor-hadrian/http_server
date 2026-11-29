//HTTP server: https://dzone.com/articles/from-go-to-rust-with-an-http-server
use std::{io, io::Read, path, thread, fs};
use hyper::{body::Body, Response, Server, Method, StatusCode};
use hyper::service::service_fn_ok;
 use hyper::rt::Future;

fn http_query_file(http_file_path_original: String, http_root_dir: &str) -> (Vec<u8>, u16) {
	let http_file_path = http_file_path_original.clone();
	/*if http_file_path_original.chars().nth(0) == Some('/') {
		// Remove leading "/" from query so it doesn't use the machine's root directory
		// https://stackoverflow.com/questions/65976432/how-to-remove-first-and-last-character-of-a-string-in-rust
		let mut chars = http_file_path.chars();
		chars.next();
		http_file_path = chars.as_str().to_owned();
	}*/
	let mut file_path = http_root_dir.to_owned() + &http_file_path;
	let not_found_error: String = format!("Not found: {}, HTTP Request path: {}", &file_path, &http_file_path_original);
	if path::Path::new(&file_path).exists() {
		// https://www.dotnetperls.com/read-bytes-rust
		if path::Path::new(&file_path).is_dir() {
			file_path.push_str("/index.html");
		}
		let f = match fs::File::open(&file_path) {
			Ok(f) => f,
			Err(_) => {
				return (not_found_error.as_bytes().to_vec(), 404);
			}
		};
		let mut reader = io::BufReader::new(f);
		let mut buffer = Vec::new();
		// Read file into vector
		reader.read_to_end(&mut buffer).expect(&format!("Could not load file {file_path} into Vec<u8>"));
		(buffer, 200)
	}
	else {
		(not_found_error.as_bytes().to_vec(), 404)
	}
}

// Non-blocking
#[allow(unused)]
pub fn spawn_server(ip_address: &str, port: u16, http_root_dir: &str) -> thread::JoinHandle<()> {
	let http_root_dir_copy = http_root_dir.to_owned();
	let router = move || {
		let http_root_dir_copy_2 = http_root_dir_copy.clone();
		service_fn_ok(move |req| {
			match(req.method(), req.uri().path()) {
				(&Method::GET, file_path) => {
					let (res_body, code) = http_query_file(file_path.to_owned(), &http_root_dir_copy_2);
					let mut res = Response::new(Body::from(res_body));
					*res.status_mut() = StatusCode::from_u16(code).expect("Invalid HTTP code returned from resources::http_query_file()");
					res
				},
				(_, _) => {
					let mut res = Response::new(Body::from("not found"));
					*res.status_mut() = StatusCode::NOT_FOUND;
					res
				}
			}
		})
	};
	let addr = format!("{}:{}", ip_address, port).parse().unwrap();
	let server = Server::bind(&addr).serve(router);
	thread::spawn(
		|| hyper::rt::run(
			server.map_err(
				|e| {
					eprintln!("server error: {}", e);
				}
			)
		)
	)
}