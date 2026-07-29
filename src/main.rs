use std::env;
use std::process;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: rlpenc <hex>[,<hex>...]");
        eprintln!("example: rlpenc 0x01,0x02,0x03");
        process::exit(2);
    }
    let input = args.join(",");
    match rlp_encoder::parse(&input) {
        Ok(item) => {
            let encoded = rlp_encoder::encode(&item);
            println!("{}", rlp_encoder::to_hex(&encoded));
        }
        Err(error) => {
            eprintln!("error: {error}");
            process::exit(1);
        }
    }
}
