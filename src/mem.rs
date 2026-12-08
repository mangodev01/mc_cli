use regex::Regex;

fn is_valid(mem: &str) -> bool {
	let re = Regex::new(r"^\d+(\.\d+)?[GMKTP]$").unwrap();
	re.is_match(mem)
}

fn can_use(mem: &str) -> bool {
	let re = Regex::new(r"(\d+(\.\d+)?)([GMKTP])").unwrap();
	let caps = re.captures(mem).unwrap();
	let number: f64 = caps[1].parse().unwrap();
	let suffix = &caps[3];

	let multiplier: u64 = match suffix {
		"P" => 1024 * 1024 * 1024 * 1024,
		"T" => 1024 * 1024 * 1024,
		"G" => 1024 * 1024, // Gigabytes to bytes
		"M" => 1024,        // Megabytes to bytes
		"K" => 1,           // Kilobytes to bytes
		_ => unreachable!(),
	};

	((number * multiplier as f64) as u64) < (sys_info::mem_info().unwrap().free as u64) * 1024
}

pub fn check_if_valid(limit: &str) {
	if !is_valid(limit) {
		eprintln!("invalid memory limit {}", limit);
		std::process::exit(-1);
	}
	if !can_use(limit) {
		eprintln!("memory limit {} is not lower than the free memory", limit);
		std::process::exit(-1);
	}
}
