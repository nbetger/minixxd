pub struct HexdumpOpts {
    pub len: Option<usize>,
    pub uppercase: bool,
    pub groupsize: usize,
    pub show_decimal_offset: bool,
    pub cols: u8,
    pub plain: bool,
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
        let mut byte_count = if self.opts.cols != 0 {
            self.opts.cols as usize
        } else {
            16
        };

        if self.opts.cols != 0 {
            byte_count = self.opts.cols as usize;
        }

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

            let hex = self.format_hex(bytes);
            if self.opts.plain {
                out.push_str(&format!("{}\n", hex));
            } else {
                let offset_str = self.format_offset(offset);
                let ascii = self.format_ascii(bytes);

                out.push_str(&format!("{}: {:<41}{}\n", offset_str, hex, ascii));
            }

            offset += byte_count;
        }
    }

    fn format_hex(&self, bytes: &[u8]) -> String {
        let mut hex = String::new();

        for i in 0..bytes.len() {
            if i != 0
                && self.opts.groupsize != 0
                && i % self.opts.groupsize == 0
                && self.opts.plain == false
            {
                hex.push(' ');
            }

            let byte = if self.opts.uppercase {
                &format!("{:02X}", &bytes[i])
            } else {
                &format!("{:02x}", &bytes[i])
            };

            hex.push_str(byte);
        }

        hex
    }

    fn format_ascii(&self, bytes: &[u8]) -> String {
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

        ascii
    }

    fn format_offset(&self, offset: usize) -> String {
        if self.opts.show_decimal_offset {
            format!("{:08}", offset)
        } else {
            format!("{:08x}", offset)
        }
    }
}
