fn char_at(seed: &[u8], mut n: u128) -> u8 {
    let l0 = seed.len() as u128;
    while n >= l0 {
        let mut k = (2 * (n - l0)).isqrt() + 1;
        if l0 + (k - 1) * k / 2 > n {
            k -= 1;
        }
        let prev_len = l0 + (k - 1) * k / 2;
        n = prev_len + (2 * k - 2) - n;
    }
    seed[n as usize]
}

fn get_password(seed: &str, start_1_based: u128, length: usize) -> String {
    let bytes = seed.as_bytes();
    let start = start_1_based - 1;
    let password_bytes: Vec<u8> = (start..start + length as u128)
        .map(|i| char_at(bytes, i))
        .collect();
    String::from_utf8(password_bytes).expect("Invalid UTF-8")
}

fn main() {
    let seed = "tqwjdmvk";
    let start = 1622 + 100000000000000_u128;
    let len = 16;
    println!("{}", get_password(seed, start, len));
}
