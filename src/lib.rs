use std::fs;

pub fn print_hexdump(file: &str) {
    let data: Vec<u8> = fs::read(file).unwrap();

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

        print!("{:08x}:", offset);
        for i in 0..bytes.len() {
            if i % 2 == 0 {
                print!(" ");
            }

            print!("{:02x}", &bytes[i]);
        }
        println!();

        offset += byte_count;
    }
}
