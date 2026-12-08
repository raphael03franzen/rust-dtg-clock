use clap::Parser;
#[derive(Parser, Debug)]
struct Args {
	//Enable color
	#[arg(long, short)]
	color: bool,
	///Print local time
	#[arg(short, long)]
	local: bool,
	///Print UTC time
	#[arg(short, long)]
	utc: bool,
}
fn main() {
	let args = Args::parse();
	if args.utc {
		let _ = dtg::print_utc(args.color);
	}
	if args.local {
		let _ = dtg::print_local(args.color);
	}
	if !args.local && !args.utc {
		let _ = dtg::print_local(args.color);
		let _ = dtg::print_utc(args.color);
	}
}
