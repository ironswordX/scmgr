#[allow(unused_imports)] // lang server for some reason does not see argaction as used
use clap::{Args, ValueEnum, builder::PossibleValuesParser, ArgAction::SetTrue};

#[derive(Args)]
#[command(next_help_heading = "Game Configuration")]
pub struct LaunchGameConfArgs {
    #[arg(long, help = "Use Feral GameMode when running the game", action = clap::ArgAction::SetTrue)]
    pub gamemode: bool
}

#[derive(Args)]
#[command(next_help_heading = "Hardware")]
pub struct LaunchHardwareArgs {
    #[arg(
        long,
        help = "Override automatic GPU vendor detection (useful in unusual configurations)",
        value_parser = PossibleValuesParser::new(["intel", "amd", "nvidia"])
    )]
    override_gpu_vendor: Option<String>
}

#[derive(Args)]
#[command(next_help_heading = "Wine Configuration")]
pub struct LaunchWineArgs {
    #[arg(long, help = "Wine runner to use")]
    wine_runner: Option<String>,

    #[arg(long, help = "Use asynchronous DXVK in Wine", action = clap::ArgAction::SetTrue)]
    wine_async_dxvk: bool
}

#[derive(ValueEnum, Clone, Debug)]
pub enum LaunchProtonFixesArgs {
    /// Apply the `umu-starcitizen` proton fixes.
    Starcitizen,

    /// Apply the default proton fixes.
    Default,

    /// Do not apply any proton fixes.
    None,
}

#[derive(Args)]
#[command(next_help_heading = "Proton Configuration")]
pub struct LaunchProtonArgs {
    #[arg(short, long, help = "Run the game using Proton instead of Wine (prone to bugs)", action = clap::ArgAction::SetTrue)]
    proton: bool,

    #[arg(long, help = "Proton runner to use (either a directory or a runner name)")]
    proton_runner: Option<String>,

    #[arg(long, help = "Specify what proton fixes to apply")]
    proton_fixes: Option<LaunchProtonFixesArgs>,

    #[arg(long, help = "Use the legacy WINED3D (OpenGL) renderer for Proton", action = clap::ArgAction::SetTrue)]
    proton_renderer_opengl: bool,

    #[arg(
        long, help = "Switch between the NTSYNC, FSYNC, and ESYNC sync implementations",
        value_parser = PossibleValuesParser::new(["ntsync", "fsync", "esync"])
    )]
    proton_sync: Option<String>,

    #[arg(long, help = "Use Wayland instead of X11 for rendering.", action = clap::ArgAction::SetTrue)]
    proton_wayland: bool
}

#[derive(Args)]
pub struct LaunchArgs {
    #[command(flatten)]
    pub game: Option<LaunchGameConfArgs>,

    #[command(flatten)]
    pub hardware: Option<LaunchHardwareArgs>,

    #[command(flatten)]
    pub wine: Option<LaunchWineArgs>,

    #[command(flatten)]
    pub proton: Option<LaunchProtonArgs>
}

pub fn launch_execute(args: LaunchArgs) {
    todo!("Actually implement launching")
}