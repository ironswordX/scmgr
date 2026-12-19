import os
import argparse
import tomlkit
from pathlib import Path
from logs import logger as create_logger

from actions.install import action_install
from actions.launch import action_launch
from actions.migrate import action_migrate
from actions.runners import action_runners

if "__compiled__" in globals():
    VERSION = os.environ.get("SCMGR_BUILD_TIME_VERSION")
else:
    VERSION = "1.2.0-alpha.3"

def merge_config(default, override):
    for key, value in override.items():
        if isinstance(value, dict) and key in default:
            merge_config(default[key], value)
        else:
            default[key] = value
    return default

def main():
    parser = argparse.ArgumentParser(
        prog="scmgr",
        description=f"scmgr (Star Citizen Manager) v{VERSION}",
        formatter_class=argparse.RawTextHelpFormatter,
        add_help=False
    )

    # MARK: opts: global
    opts_general = parser.add_argument_group("General Options")
    opts_general.add_argument("-h", "--help", action="help", help="Show this help message and exit")
    opts_general.add_argument("-v", "--verbose", action="store_true", default=False, help="Enable verbose output")
    opts_general.add_argument("-c", "--config", type=Path, default=Path.home() / ".config/scmgr.toml", help="Path to configuration file")
    opts_general.add_argument("-g", "--game-dir", type=Path, help="Use an alternate Star Citizen installation location")

    actions = parser.add_subparsers(dest="action", title="Actions", required=True)

    actions_version = actions.add_parser("version", help="Show the version of scmgr")
    def action_version(_, __, ___):
        print(f"scmgr (Star Citizen Manager) version {VERSION}")
    actions_version.set_defaults(func=action_version, action="version")

    # MARK: action def: install
    actions_install = actions.add_parser("install", help="Install Star Citizen")
    actions_install.set_defaults(func=action_install, action="install")
    actions_install.add_argument("game_dir", nargs="?", default="~/Games/star-citizen", help="Specify the game directory for installation\n(Default: ~/Games/star-citizen)")
    actions_install.add_argument("--install-dxvk-nvapi", action="store_true", default=False, help="Add support for NVIDIA-specific features (i.e. DLSS)")

    # MARK: action def: launch
    actions_launch = actions.add_parser("launch", help="Launch Star Citizen")
    actions_launch.set_defaults(func=action_launch, action="launch")    

    launch_opts_game = actions_launch.add_argument_group("Game Configuration")
    launch_opts_game.add_argument("--gamemode", help="Use Feral GameMode when running the game")

    launch_opts_hardware = actions_launch.add_argument_group("Hardware")
    launch_opts_hardware.add_argument("--override-gpu-vendor", choices=["intel", "amd", "nvidia"], help="Override automatic GPU vendor detection (useful in unusual configurations)")
    launch_opts_hardware.add_argument("--nvidia-vram-exhaustion-fix-dxvk", help="!! EXPERIMENTAL !! Adds DXVK configuration to Wine/Proton to fix VRAM exhaustion issues. Expected format: `vram`, where `vram` is the amount of VRAM in MiB.")
    launch_opts_hardware.add_argument("--nvidia-vram-exhaustion-fix-vulkan", help="!! EXPERIMENTAL !! Adds Vulkan configuration to Wine/Proton to fix VRAM exhaustion issues. Expected format: `vram,devid`, where `vram` is the amount of VRAM in MiB, and `devid` is the PCI device ID of the GPU (i.e. `0x28a1`)")

    launch_opts_wine = actions_launch.add_argument_group("Wine Configuration")
    launch_opts_wine.add_argument("--wine-runner", default="lug-wine", help="Wine runner to use")
    launch_opts_wine.add_argument("--wine-async-dxvk", action="store_true", help="Use asynchronous DXVK in Wine")

    launch_opts_proton = actions_launch.add_argument_group("Proton Configuration")
    launch_opts_proton.add_argument("-p", "--proton", action="store_true", help="Run the game using Proton instead of Wine (prone to bugs)")
    launch_opts_proton.add_argument("--proton-runner", help="Proton runner to use (either a directory or a runner name)")

    launch_opt_protonfixes_options = {
        "starcitizen": "Apply the `umu-starcitizen` proton fixes.",
        "default": "Apply the default proton fixes.",
        "none": "Do not apply any proton fixes.",
    }

    launch_opts_proton.add_argument(
        "--proton-fixes",
        choices=launch_opt_protonfixes_options,
        help="Specify what proton fixes to apply:\n" +
        "\n".join(f"\t{k}: {v}" for k, v in launch_opt_protonfixes_options.items())
    )

    launch_opts_proton.add_argument("--proton-renderer-opengl", action="store_true", help="Use the legacy WINED3D (OpenGL) renderer for Proton")
    launch_opts_proton.add_argument("--proton-sync", choices=["ntsync", "fsync", "esync"], help="Switch between the NTSYNC, FSYNC, and ESYNC sync implementations")
    launch_opts_proton.add_argument("--proton-wayland", action="store_true", help="Use Wayland instead of X11 for rendering.")

    # MARK: action def: migrate
    actions_migrate = actions.add_parser("migrate", help="Migrate from lug-helper")
    actions_migrate.set_defaults(func=action_migrate, action="migrate")

    # MARK: action def: runners
    actions_runners = actions.add_parser("runners", help="Manage installed Wine runners")
    actions_runners.set_defaults(func=action_runners, action="runners")
    runners_actions = actions_runners.add_subparsers(dest="runner_action", title="Runner Actions", required=True)
    runners_actions.add_parser("update", help="Update Wine runner")

    opts = parser.parse_args()

    logger = create_logger(opts.verbose)

    # MARK: default config
    # TODO: add additional defaults
    config = {
        "game": {
            "path": "~/Games/star-citizen/",
            "proton": {
                "fixes": "starcitizen",
                "sync": "ntsync",
                "renderer": {
                    "opengl": False
                }
            },
            "graphics": {
                "shaders": {
                    "cache_size": "10G"
                }
            }
        }
    }

    # MARK: load config
    if opts.config.exists():
        with opts.config.open("rb") as f:
            user_config = tomlkit.load(f)
            config = merge_config(config, user_config)
            logger.debug("Loaded config file")

    elif opts.action != "install":
        logger.warning("Configuration file does not exist! All parameters will use their default values.")
    
    return opts.func(logger, opts, config)

if __name__ == "__main__":
    main()