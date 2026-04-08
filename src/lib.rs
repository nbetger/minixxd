pub fn print_hexdump(data: &[u8]) {
    let mut offset = 0;
    let mut byte_count = 16;

    loop {
        if data.len() == offset {
            break;
        }

        if data.len() < offset + byte_count {
            byte_count = data.len() - offset;
        }

        let bytes = &data[offset..offset + byte_count];

        let mut hex = String::new();

        for i in 0..bytes.len() {
            if i % 2 == 0 {
                hex.push(' ');
            }

            hex.push_str(&format!("{:02x}", &bytes[i]));
        }

        let ascii: String = bytes
            .iter()
            .map(|&b| {
                if b.is_ascii_graphic() || b == b' ' {
                    b as char
                } else {
                    '.'
                }
            })
            .collect();

        println!("{:08x}:{:<42}{}", offset, hex, ascii);

        offset += byte_count;
    }
}
