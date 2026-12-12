pub fn address_of(slot: &str) -> String {
    format!("ptr {slot}")
}

pub fn load(ty: &str, pointer: &str) -> String {
    format!("load {ty}, ptr {pointer}")
}

pub fn store(ty: &str, value: &str, pointer: &str) -> String {
    format!("store {ty} {value}, ptr {pointer}")
}

pub fn gep(ty: &str, pointer: &str, index: &str) -> String {
    format!("getelementptr {ty}, ptr {pointer}, i64 {index}")
}
