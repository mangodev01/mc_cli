mod app;
mod assets;
mod conf;
mod fs;
mod java;
mod maven;
mod mem;
mod modrinth;
mod util;
mod version;

mod babric;
mod fabric;
/// fabric-like
mod fabric_like;
mod labric;
mod ornithe;
mod quilt;

/// uh idk
mod liteloader;
mod rift;
mod risugami;

/// vanilla
mod vanilla;

/// other
mod mrpack;

use clap::{CommandFactory as _, Parser};
use cli_table::{Cell as _, Table};
use color_print::ceprintln;
use directories::ProjectDirs;
use indicatif::MultiProgress;

use crate::{
	app::{McLoader, Subcommand},
	babric::schema::Babric,
	fabric::schema::Fabric,
	labric::schema::Labric,
	liteloader::schema::Liteloader,
	ornithe::schema::Ornithe,
	quilt::schema::Quilt,
	rift::schema::Rift,
	risugami::schema::Risugami,
	vanilla::schema::Vanilla,
};

async fn run<L: for<'a> McLoader<'a> + Default>(
	args: impl for<'b> app::IntoMcCtx<'b>,
	conf: &'static conf::Conf,
	dirs: &'static util::LauncherDirs,
) {
	let mp = MultiProgress::new();
	let ctx = args.ctx(conf, dirs, &mp);
	let mut loader = L::default();

	loader.install(&ctx).await;

	if !ctx.install_only {
		loader.launch(ctx.into_launch(vec![], false));
	}
}

async fn run_tweak<L: for<'a> McLoader<'a> + Default>(
	args: impl for<'b> app::IntoMcCtx<'b>,
	conf: &'static conf::Conf,
	dirs: &'static util::LauncherDirs,
	tweak: &str,
) {
	let mp = MultiProgress::new();
	let ctx = args.ctx(conf, dirs, &mp);
	let mut loader = L::default();

	loader.install(&ctx).await;

	if !ctx.install_only {
		loader.launch(ctx.into_launch(vec!["--tweakClass".to_string(), tweak.to_string()], true));
	}
}

#[tokio::main]
async fn main() {
	let pdirs = ProjectDirs::from("me", "illia", "mc_cli").unwrap();
	let dirs = util::LauncherDirs::from_pdirs(pdirs);

	let conf: &'static conf::Conf = Box::leak(Box::new(
		if let Ok(conf) = std::fs::read_to_string(dirs.launcher_config()) {
			match toml::from_str::<conf::Conf>(&conf) {
				Ok(conf) => conf,
				Err(e) => {
					ceprintln!("<r>{}</>", e);

					std::process::exit(-1)
				}
			}
		} else {
			let conf = conf::Conf::default();
			let txt = toml::to_string_pretty(&conf).unwrap();

			let _ = std::fs::write(dirs.launcher_config(), txt);

			conf
		},
	));

	let dirs: &'static util::LauncherDirs =
		Box::leak(Box::new(dirs.with_game_dir_mode(conf.game.game_dir_mode)));

	let app = app::App::parse();

	match app.command {
		Subcommand::Complete { shell } => clap_complete::generate(
			shell,
			&mut app::App::command(),
			env!("CARGO_PKG_NAME"),
			&mut std::io::stdout(),
		),
		Subcommand::Schema => println!(
			"{}",
			serde_json::to_string_pretty(&schemars::schema_for!(conf::Conf)).unwrap()
		),
		Subcommand::Vanilla(a) => run::<Vanilla>(a, conf, dirs).await,
		Subcommand::Javaagent(a) => run::<Vanilla>(a, conf, dirs).await,
		Subcommand::Fabric(a) => run::<Fabric>(a, conf, dirs).await,
		Subcommand::Labric(a) => run::<Labric>(a, conf, dirs).await,
		Subcommand::Babric(a) => run::<Babric>(a, conf, dirs).await,
		Subcommand::Ornithe(a) => run::<Ornithe>(a, conf, dirs).await,
		Subcommand::Quilt(a) => run::<Quilt>(a, conf, dirs).await,
		Subcommand::Risugami(a) => run::<Risugami>(a, conf, dirs).await,
		Subcommand::Liteloader(a) => {
			run_tweak::<Liteloader>(
				a,
				conf,
				dirs,
				"com.mumfrey.liteloader.launch.LiteLoaderTweaker",
			)
			.await
		}
		Subcommand::Rift(a) => {
			run_tweak::<Rift>(
				a,
				conf,
				dirs,
				"org.dimdev.riftloader.launch.RiftLoaderClientTweaker",
			)
			.await
		}

		Subcommand::Install { mrpack } => {
			mrpack::install(dirs, mrpack).await;
		}

		Subcommand::Modrinth { cmd } => {
			let cmd = modrinth::cli::ModrinthCmd::from(cmd);

			if let Err(e) = cmd.handle(dirs).await {
				ceprintln!("<r>{}</>", e);
				std::process::exit(-1);
			};
		}

		Subcommand::Open { target } => {
			let kind = target.kind();

			let version_dirs = target.version_dir_name().map(|name| {
				let ver_dir = dirs.vers_dir().join(&name);

				if !ver_dir.is_dir() {
					ceprintln!("<r>version not installed: {}</>", name);
					std::process::exit(-1);
				}

				dirs.clone().with_version_dir(ver_dir)
			});

			let dirs = version_dirs.as_ref().unwrap_or(dirs);

			open::that(dirs.dir_for_target(kind)).unwrap()
		}
		Subcommand::Versions => {
			let path = dirs.vers_dir();

			println!("Installed versions:");

			let mut rows = vec![vec!["type".cell(), "name".cell()]];

			// Then add directories
			for dir_entry in path.read_dir().unwrap() {
				let path = dir_entry.unwrap().path();
				let fname = path.file_name().unwrap().to_str().unwrap();

				let (type_name, colored_type) = if fname.starts_with("fabric-") {
					("fabric", "fabric")
				} else if fname.starts_with("liteloader-") {
					("liteloader", "liteloader")
				} else if fname.starts_with("quilt-") {
					("quilt", "quilt")
				} else if fname.starts_with("risugami-") {
					("risugami", "risugami")
				} else if fname.starts_with("ornithe-") {
					("ornithe", "ornithe")
				} else if fname.starts_with("babric-") {
					("babric", "babric")
				} else if fname.starts_with("labric-") {
					("labric", "legacy_fabric")
				} else if fname.starts_with("rift-") {
					("rift", "rift")
				} else {
					("vanilla", "vanilla")
				};

				let name = fname
					.strip_prefix(&format!("{}-", type_name))
					.unwrap_or(fname);

				rows.push(vec![colored_type.cell(), name.cell()]);
			}

			// Create table and print
			let table = rows.table();
			println!("{}", table.display().unwrap());
		}
		Subcommand::Java { action } => {
			action.run(MultiProgress::new(), conf, dirs).await;
		}
	}
}
