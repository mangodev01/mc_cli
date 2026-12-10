use env_logger::fmt::style::*;
use env_logger::{Env, TimestampPrecision};
use std::io::Write as _;

pub fn init(verbose: u8) {
	let default = match verbose {
		0 => "warn",
		1 => "info",
		2 => "debug",
		_ => "trace",
	};

	env_logger::Builder::from_env(Env::default().default_filter_or(default))
		.format_timestamp(None)
		.format_target(true)
		.format_timestamp(cfg!(debug_assertions).then_some(TimestampPrecision::Nanos))
		.format(|buf, record| {
			let (bg, label) = match record.level() {
				log::Level::Error => (Color::Ansi(AnsiColor::Red), "error"),
				log::Level::Warn => (Color::Ansi(AnsiColor::Yellow), "warn"),
				log::Level::Info => (Color::Ansi(AnsiColor::Blue), "info"),
				log::Level::Debug => (Color::Ansi(AnsiColor::Magenta), "debug"),
				log::Level::Trace => (Color::Ansi256(Ansi256Color(240)), "trace"),
			};

			let badge = Style::new()
				.bg_color(Some(bg))
				.fg_color(Some(Color::Ansi(AnsiColor::BrightWhite)));

			let bold = Style::new().bold();

			if cfg!(debug_assertions)
				&& let (Some(file), Some(line)) = (record.file(), record.line())
			{
				write!(buf, "{file}:{bold}{line}{bold:#}: ")?;
			}

			writeln!(buf, "{badge} {label:^5} {badge:#} {}", record.args())
		})
		.init();
}
