## minixxd

A toy xxd implementation created while exploring Rust.

## Usage

Basic hexdump of a file:
```bash
minixxd file.txt

# output: 
# 00000000: 7465 7374 0a                             test.
```

stdin to hexdump:
```bash
cat file.txt | minixxd

# output: 
# 00000000: 7465 7374 0a                             test.
```

Write hexdump to a file:
```bash
minixxd file.txt out.txt
```

Limit the hexdump length to `n` bytes:
```bash
minixxd -l 2 file.txt

# output: 
# 00000000: 7465                                     te
```

Set `n` bytes per row:
```bash
minixxd -c 2 file.txt

# output: 
# 00000000: 7465                                     te
# 00000002: 7374                                     st
# 00000004: 0a                                       .
```

All options:
```
Usage: minixxd [OPTIONS] [PATH] [OUT_PATH]

Arguments:
  [PATH]      Path of the file to read
  [OUT_PATH]  Output path

Options:
  -l, --len <LEN>              Stop after writing <len> bytes
  -d                           Show offset in decimal
  -u                           Display letters in uppercase
  -g, --groupsize <GROUPSIZE>  Number of bytes per column [default: 2]
  -c, --cols <COLS>            Format <cols> bytes per line [default: 16]
  -p, --plain                  Omit offset and ASCII
  -h, --help                   Print help
  -V, --version                Print version
```

