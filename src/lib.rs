use anstyle::{AnsiColor, Color, Style};
use time::{OffsetDateTime, UtcOffset};

pub fn print_local(color: bool) -> anyhow::Result<()> {
	Ok(print("Local", OffsetDateTime::now_local()?, color))
}
pub fn print_utc(color: bool) {
	print("UTC", OffsetDateTime::now_utc(), color);
}
fn print(label: &str, dt: OffsetDateTime, color: bool) {
	let tz = UtcOffset::from_hms(dt.offset().whole_hours(), 0, 0).unwrap();
	let dt = dt.to_offset(tz);

	let tz = military_tz(dt.offset());
	let day = dt.day();
	let hour = dt.hour();
	let minute = dt.minute();
	let month = dt.month();
	let year = dt.year() % 100;
	if color {
		const CYAN: Style = Style::new().fg_color(Some(Color::Ansi(AnsiColor::Cyan)));
		const GREEN: Style = Style::new().fg_color(Some(Color::Ansi(AnsiColor::Green)));
		const RED: Style = Style::new().fg_color(Some(Color::Ansi(AnsiColor::Red)));
		const RESET: anstyle::Reset = anstyle::Reset;
		println!(
			"{GREEN}{label}:\t{RED}{day:02}{CYAN}{hour:02}{minute:02}{GREEN}{tz}{RED}{month:.3}{year:02}{RESET}"
		);
	} else {
		println!("{label}:\t{day:02}{hour:02}{minute:02}{tz}{month:.3}{year:02}");
	}
}
fn military_tz(offset: UtcOffset) -> char {
	const ZONES: &[u8; 26] = b"YXWVUTSRQPONZABCDEFGHIKLMN";
	let idx = (offset.whole_hours() + 12) as usize;
	ZONES.get(idx).map(|&b| b as char).unwrap_or('?')
}
