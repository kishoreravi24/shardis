pub fn parse(buf: &[u8], n: usize) -> Vec<String> {
    /*
        need to check b'*' in b[0]
        \r\n$3\r\nset\r\n -> i need to get '$3' and take the count, \r\n count \r\n
    */
    let resp = &buf[..n];
    let mut tokens: Vec<String> = Vec::new();
    let mut start = 0;
    let mut i = 0;

    while i+1 < resp.len() {
        if resp[i] == b'\r' && resp[i+1] == b'\n' {
            let slice = &resp[start..i];
            println!("Pushing: {:?}", slice);

            // we need to skip $3 or *3
            if !slice.starts_with(b"*") && !slice.starts_with(b"$") {
                if let Ok(val) = std::str::from_utf8(slice) {
                    tokens.push(val.to_string());
                }
            }

            i += 2;
            start = i;
        } else {
            i += 1;
        }
    }

    tokens
}