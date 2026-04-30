# regex-to-wordlist
Generate a wordlist from a regex pattern

Usage: genwordlist.exe [OPTIONS] --regex <REGEX>

Options:
  -r, --regex <REGEX>            
  -o, --output <OUTPUT>          [default: wordlist.txt]
  -m, --max-repeat <MAX_REPEAT>  [default: 5]
  -h, --help                     Print help
  -V, --version                  Print version

# IMPORTANT
Wordlists are stored entirely in memory while being created.
I will change this later to an incremental writing approach.
