pub struct HexdumpOpts {
    pub len: Option<usize>,
    pub uppercase: bool,
    pub groupsize: usize,
    pub show_decimal_offset: bool,
}

pub struct Hexdump {
    opts: HexdumpOpts,
}

impl Hexdump {
    pub fn new(opts: HexdumpOpts) -> Self {
        Self { opts }
    }

    pub fn format(&self, data: &[u8]) -> String {
        let mut offset = 0;
        let mut byte_count = 16;

        let len = self.opts.len.unwrap_or(data.len());

        let data = if len < data.len() {
            &data[0..len]
        } else {
            data
        };

        let mut out = String::new();

        loop {
            if data.len() == offset {
                return out;
            }

            if data.len() < offset + byte_count {
                byte_count = data.len() - offset;
            }

            let bytes = &data[offset..offset + byte_count];

            let mut hex = String::new();

            for i in 0..bytes.len() {
                if i != 0 && self.opts.groupsize != 0 && i % self.opts.groupsize == 0 {
                    hex.push(' ');
                }

                let byte = if self.opts.uppercase {
                    &format!("{:02X}", &bytes[i])
                } else {
                    &format!("{:02x}", &bytes[i])
                };

                hex.push_str(byte);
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

            let offset_str = if self.opts.show_decimal_offset {
                &format!("{:08}", offset)
            } else {
                &format!("{:08x}", offset)
            };

            out.push_str(&format!("{}: {:<41}{}\n", offset_str, hex, ascii));

            offset += byte_count;
        }
    }
}
