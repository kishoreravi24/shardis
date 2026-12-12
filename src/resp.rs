pub fn parse(buf: &[u8]) -> Option<Vec<String>> {
    let mut tokens: Vec<String> = Vec::new();
    let mut expected: Option<usize> = None;
    let mut start = 0;
    let mut i = 0;
    
    while i+1 < buf.len() {
        if buf[i] == b'\r' && buf[i+1] == b'\n' {
            let slice = &buf[start..i];
            
            // Expected
            if slice.starts_with(b"*") {
                let count: usize = std::str::from_utf8(&slice[1..]).ok()?.parse().ok()?;
                expected = Some(count);
                i += 2;
                start = i;
            } else if slice.starts_with(b"$") {
                // Actual work
                let count: usize = std::str::from_utf8(&slice[1..]).ok()?.parse().ok()?;
                
                let data_start = i+2;
                let data_end = data_start+count;
                if data_end + 2 > buf.len() {
                    eprintln!("Error !! Buf len reached - check the resp");
                    break;
                }
                tokens.push(String::from_utf8_lossy(&buf[data_start..data_end]).to_string());
                i = data_end+2;
                start = i;
            } else {
                return None;
            }
        } else {
            i += 1;
        }
    }
    
    if expected != Some(tokens.len()) {
        None
    } else {
        Some(tokens)
    }
}
