pub mod io {
    use std::io::{self, Read, Write};

    pub fn print(s: &str) { print!("{s}"); let _ = io::stdout().flush(); }
    pub fn println(s: &str) { println!("{s}"); }
    pub fn read_line() -> Result<String, String> {
        let mut s = String::new();
        io::stdin().read_line(&mut s).map_err(|e| e.to_string())?;
        Ok(s)
    }
    pub fn read_all() -> Result<String, String> {
        let mut s = String::new();
        io::stdin().read_to_string(&mut s).map_err(|e| e.to_string())?;
        Ok(s)
    }
}

pub mod fs {
    use std::fs;
    pub fn read(p: &str) -> Result<String, String> { fs::read_to_string(p).map_err(|e| e.to_string()) }
    pub fn read_bytes(p: &str) -> Result<Vec<u8>, String> { fs::read(p).map_err(|e| e.to_string()) }
    pub fn write(p: &str, s: &str) -> Result<(), String> { fs::write(p, s).map_err(|e| e.to_string()) }
    pub fn append(p: &str, s: &str) -> Result<(), String> {
        use std::io::Write;
        let mut f = fs::OpenOptions::new().create(true).append(true).open(p).map_err(|e| e.to_string())?;
        f.write_all(s.as_bytes()).map_err(|e| e.to_string())
    }
    pub fn exists(p: &str) -> bool { std::path::Path::new(p).exists() }
    pub fn remove(p: &str) -> Result<(), String> { fs::remove_file(p).map_err(|e| e.to_string()) }
    pub fn mkdir(p: &str) -> Result<(), String> { fs::create_dir_all(p).map_err(|e| e.to_string()) }
    pub fn copy(a: &str, b: &str) -> Result<u64, String> { fs::copy(a, b).map_err(|e| e.to_string()) }
    pub fn rename(a: &str, b: &str) -> Result<(), String> { fs::rename(a, b).map_err(|e| e.to_string()) }
}

pub mod net {
    use std::net::{TcpListener, TcpStream, UdpSocket, ToSocketAddrs};
    pub fn tcp_connect(a: &str) -> Result<TcpStream, String> { TcpStream::connect(a).map_err(|e| e.to_string()) }
    pub fn tcp_listen(a: &str) -> Result<TcpListener, String> { TcpListener::bind(a).map_err(|e| e.to_string()) }
    pub fn udp_bind(a: &str) -> Result<UdpSocket, String> { UdpSocket::bind(a).map_err(|e| e.to_string()) }
    pub fn resolve(a: &str) -> Result<Vec<String>, String> {
        a.to_socket_addrs().map(|it| it.map(|x| x.to_string()).collect()).map_err(|e| e.to_string())
    }
}

pub mod sys {
    pub fn os() -> &'static str { std::env::consts::OS }
    pub fn arch() -> &'static str { std::env::consts::ARCH }
    pub fn env(k: &str) -> Option<String> { std::env::var(k).ok() }
    pub fn set_env(k: &str, v: &str) { unsafe { std::env::set_var(k, v) } }
    pub fn args() -> Vec<String> { std::env::args().collect() }
    pub fn exit(n: i32) -> ! { std::process::exit(n) }
}

pub mod mem {
    pub fn copy(b: &[u8]) -> Vec<u8> { b.to_vec() }
    pub fn size<T>(v: &T) -> usize { std::mem::size_of_val(v) }
    pub fn equal(a: &[u8], b: &[u8]) -> bool { a == b }
}

pub mod thr {
    use std::thread::{self, JoinHandle};
    pub fn spawn<F, T>(f: F) -> JoinHandle<T> where F: FnOnce() -> T + Send + 'static, T: Send + 'static { thread::spawn(f) }
    pub fn sleep(ms: u64) { thread::sleep(std::time::Duration::from_millis(ms)); }
}

pub mod col {
    pub type List<T> = Vec<T>;
    pub type Map<K, V> = std::collections::HashMap<K, V>;
    pub type Set<T> = std::collections::HashSet<T>;
    pub type Queue<T> = std::collections::VecDeque<T>;
}

pub mod str {
    pub fn len(s: &str) -> usize { s.chars().count() }
    pub fn contains(s: &str, p: &str) -> bool { s.contains(p) }
    pub fn upper(s: &str) -> String { s.to_uppercase() }
    pub fn lower(s: &str) -> String { s.to_lowercase() }
    pub fn trim(s: &str) -> String { s.trim().to_string() }
    pub fn split(s: &str, p: &str) -> Vec<String> { s.split(p).map(str::to_string).collect() }
    pub fn replace(s: &str, a: &str, b: &str) -> String { s.replace(a, b) }
}

pub mod math {
    pub fn abs(x: f64) -> f64 { x.abs() }
    pub fn sqrt(x: f64) -> f64 { x.sqrt() }
    pub fn sin(x: f64) -> f64 { x.sin() }
    pub fn cos(x: f64) -> f64 { x.cos() }
    pub fn tan(x: f64) -> f64 { x.tan() }
    pub fn pow(x: f64, y: f64) -> f64 { x.powf(y) }
    pub fn floor(x: f64) -> f64 { x.floor() }
    pub fn ceil(x: f64) -> f64 { x.ceil() }
}

pub mod time {
    use std::time::{SystemTime, UNIX_EPOCH};
    pub fn unix_seconds() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs() }
    pub fn unix_millis() -> u128 { SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() }
    pub fn sleep(ms: u64) { std::thread::sleep(std::time::Duration::from_millis(ms)); }
}

pub mod proc {
    pub fn run(p: &str, args: &[&str]) -> Result<i32, String> {
        let s = std::process::Command::new(p).args(args).status().map_err(|e| e.to_string())?;
        Ok(s.code().unwrap_or(-1))
    }
}

pub mod json {
    pub fn parse(s: &str) -> Result<serde_json::Value, String> { serde_json::from_str(s).map_err(|e| e.to_string()) }
    pub fn stringify(v: &serde_json::Value) -> Result<String, String> { serde_json::to_string(v).map_err(|e| e.to_string()) }
}

pub mod rand {
    pub fn u64() -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        std::time::SystemTime::now().hash(&mut h);
        std::thread::current().id().hash(&mut h);
        h.finish()
    }
}
