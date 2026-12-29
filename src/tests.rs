#![expect(clippy::unwrap_used)]

use crate::{
    actual_main,
    cli::{Gerium, FilterArguments, ModpackSubCommands, Platform, ProfileSubCommands, SubCommands},
};
use libium::config::structs::ModLoader;
use std::{
    assert_matches,
    env::current_dir,
    fs::{copy, create_dir_all},
    path::PathBuf,
};

const DEFAULT: Gerium = Gerium {
    subcommand: SubCommands::Profile { subcommand: None },
    threads: None,
    parallel_tasks: 10,
    github_token: None,
    curseforge_api_key: None,
    config_file: None,
};

fn get_args(subcommand: SubCommands, config_file: Option<&str>) -> Gerium {
    let running = PathBuf::from(".")
        .join("tests")
        .join("configs")
        .join("running")
        .join(format!("{:X}.json", rand::random::<u32>()));
    let _ = create_dir_all(running.parent().unwrap());
    if let Some(config_file) = config_file {
        copy(format!("./tests/configs/{config_file}.json"), &running).unwrap();
    }
    Gerium {
        subcommand,
        config_file: Some(running),
        ..DEFAULT
    }
}

// TODO
// #[tokio::test(flavor = "multi_thread")]
// async fn arg_parse() {}

#[tokio::test(flavor = "multi_thread")]
async fn create_profile_no_profiles_to_import() {
    assert_matches!(
        actual_main(get_args(
            SubCommands::Profile {
                subcommand: Some(ProfileSubCommands::Create {
                    // There should be no other profiles to import mods from
                    import: Some(None),
                    game_version: vec!["1.21.4".to_owned()],
                    mod_loader: Some(ModLoader::Fabric),
                    name: Some("Test Profile".to_owned()),
                    output_dir: Some(current_dir().unwrap().join("tests").join("mods")),
                })
            },
            None,
        ))
        .await,
        Err(_),
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn create_profile_rel_dir() {
    assert_matches!(
        actual_main(get_args(
            SubCommands::Profile {
                subcommand: Some(ProfileSubCommands::Create {
                    // There should be no other profiles to import mods from
                    import: Some(None),
                    game_version: vec!["1.21.4".to_owned()],
                    mod_loader: Some(ModLoader::Fabric),
                    name: Some("Test Profile".to_owned()),
                    output_dir: Some(PathBuf::from(".").join("tests").join("mods")),
                })
            },
            None,
        ))
        .await,
        Err(_),
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn create_profile_import_mods() {
    assert_matches!(
        actual_main(get_args(
            SubCommands::Profile {
                subcommand: Some(ProfileSubCommands::Create {
                    // There should be no other profiles to import mods from
                    import: Some(Some("Default Modded".to_owned())),
                    game_version: vec!["1.21.4".to_owned()],
                    mod_loader: Some(ModLoader::Fabric),
                    name: Some("Test Profile".to_owned()),
                    output_dir: Some(current_dir().unwrap().join("tests").join("mods")),
                })
            },
            Some("one_profile_full"),
        ))
        .await,
        Ok(()),
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn create_profile_existing_name() {
    assert_matches!(
        actual_main(get_args(
            SubCommands::Profile {
                subcommand: Some(ProfileSubCommands::Create {
                    import: None,
                    game_version: vec!["1.21.4".to_owned()],
                    mod_loader: Some(ModLoader::Fabric),
                    name: Some("Default Modded".to_owned()),
                    output_dir: Some(current_dir().unwrap().join("tests").join("mods"))
                })
            },
            None,
        ))
        .await,
        Ok(()),
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn create_profile() {
    assert_matches!(
        actual_main(get_args(
            SubCommands::Profile {
                subcommand: Some(ProfileSubCommands::Create {
                    import: None,
                    game_version: vec!["1.21.4".to_owned()],
                    mod_loader: Some(ModLoader::Fabric),
                    name: Some("Test Profile".to_owned()),
                    output_dir: Some(current_dir().unwrap().join("tests").join("mods"))
                })
            },
            None,
        ))
        .await,
        Ok(()),
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn add_modrinth() {
    assert_matches!(
        actual_main(get_args(
            SubCommands::Add {
                identifiers: vec!["scalablelux".to_owned()],
                force: false,
                filters: FilterArguments::default(),
            },
            Some("empty_profile"),
        ))
        .await,
        Ok(()),
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn add_curseforge() {
    assert_matches!(
        actual_main(get_args(
            SubCommands::Add {
                identifiers: vec!["428912".to_owned()],
                force: false,
                filters: FilterArguments::default(),
            },
            Some("empty_profile"),
        ))
        .await,
        Ok(()),
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn add_github() {
    assert_matches!(
        actual_main(get_args(
            SubCommands::Add {
                identifiers: vec!["CaffeineMC/lithium".to_owned()],
                force: false,
                filters: FilterArguments::default(),
            },
            Some("empty_profile"),
        ))
        .await,
        Ok(()),
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn add_all() {
    assert_matches!(
        actual_main(get_args(
            SubCommands::Add {
                identifiers: vec![
                    "scalablelux".to_owned(),
                    "428912".to_owned(),
                    "CaffeineMC/lithium".to_owned()
                ],
                force: false,
                filters: FilterArguments::default(),
            },
            Some("empty_profile"),
        ))
        .await,
        Ok(()),
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn already_added() {
    assert_matches!(
        actual_main(get_args(
            SubCommands::Add {
                identifiers: vec![
                    "scalablelux".to_owned(),
                    "428912".to_owned(),
                    "CaffeineMC/lithium".to_owned()
                ],
                force: false,
                filters: FilterArguments::default(),
            },
            Some("one_profile_full"),
        ))
        .await,
        Ok(()),
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn add_all_pinned() {
    assert_matches!(
        actual_main(get_args(
            SubCommands::Add {
                identifiers: vec![
                    "scalablelux:819FoL1q".to_owned(),
                    "428912:10183173".to_owned(),
                    "CaffeineMC/lithium:RA_kwDODWh26841dyN5".to_owned()
                ],
                force: false,
                filters: FilterArguments::default(),
            },
            Some("empty_profile"),
        ))
        .await,
        Ok(()),
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn add_all_invalid_pins() {
    assert_matches!(
        actual_main(get_args(
            SubCommands::Add {
                identifiers: vec![
                    "scalablelux:819FoL1r".to_owned(),
                    "428912:10183174".to_owned(),
                    "CaffeineMC/lithium:kwDODijHac4Kh".to_owned()
                ],
                force: false,
                filters: FilterArguments::default(),
            },
            Some("empty_profile"),
        ))
        .await,
        Err(_),
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn scan() {
    assert_matches!(
        actual_main(get_args(
            SubCommands::Scan {
                platform: Platform::default(),
                directory: Some(current_dir().unwrap().join("tests").join("test_mods")),
                force: false,
            },
            Some("empty_profile"),
        ))
        .await,
        Ok(()),
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn modpack_add_modrinth() {
    assert_matches!(
        actual_main(get_args(
            SubCommands::Modpack {
                subcommand: Some(ModpackSubCommands::Add {
                    identifier: "1KVo5zza".to_owned(),
                    output_dir: Some(current_dir().unwrap().join("tests").join("mods")),
                    install_overrides: Some(true),
                })
            },
            Some("empty")
        ))
        .await,
        Ok(()),
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn modpack_add_curseforge() {
    assert_matches!(
        actual_main(get_args(
            SubCommands::Modpack {
                subcommand: Some(ModpackSubCommands::Add {
                    identifier: "452013".to_owned(),
                    output_dir: Some(current_dir().unwrap().join("tests").join("mods")),
                    install_overrides: Some(true),
                })
            },
            Some("empty")
        ))
        .await,
        Ok(()),
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn list_no_profile() {
    assert_matches!(
        actual_main(get_args(
            SubCommands::List {
                verbose: false,
                markdown: false
            },
            Some("empty"),
        ))
        .await,
        Err(_),
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn list_empty_profile() {
    assert_matches!(
        actual_main(get_args(
            SubCommands::List {
                verbose: false,
                markdown: false
            },
            Some("empty_profile"),
        ))
        .await,
        Err(_),
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn list() {
    assert_matches!(
        actual_main(get_args(
            SubCommands::List {
                verbose: false,
                markdown: false
            },
            Some("one_profile_full"),
        ))
        .await,
        Ok(()),
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn list_verbose() {
    assert_matches!(
        actual_main(get_args(
            SubCommands::List {
                verbose: true,
                markdown: false
            },
            Some("one_profile_full"),
        ))
        .await,
        Ok(()),
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn list_markdown() {
    assert_matches!(
        actual_main(get_args(
            SubCommands::List {
                verbose: true,
                markdown: true
            },
            Some("one_profile_full"),
        ))
        .await,
        Ok(()),
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn list_profiles() {
    assert_matches!(
        actual_main(get_args(
            SubCommands::Profiles,
            Some("two_profiles_one_empty"),
        ))
        .await,
        Ok(()),
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn list_modpacks() {
    assert_matches!(
        actual_main(get_args(
            SubCommands::Modpacks,
            Some("two_modpacks_mdactive"),
        ))
        .await,
        Ok(()),
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn upgrade() {
    assert_matches!(
        actual_main(get_args(SubCommands::Upgrade, Some("one_profile_full"))).await,
        Ok(()),
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn upgrade_md_modpacks() {
    assert_matches!(
        actual_main(get_args(
            SubCommands::Modpack {
                subcommand: Some(ModpackSubCommands::Upgrade)
            },
            Some("two_modpacks_mdactive")
        ))
        .await,
        Ok(()),
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn upgrade_cf_modpack() {
    assert_matches!(
        actual_main(get_args(
            SubCommands::Modpack {
                subcommand: Some(ModpackSubCommands::Upgrade)
            },
            Some("two_modpacks_cfactive")
        ))
        .await,
        Ok(()),
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn profile_switch() {
    assert_matches!(
        actual_main(get_args(
            SubCommands::Profile {
                subcommand: Some(ProfileSubCommands::Switch {
                    profile_name: Some("Profile Two".to_owned())
                })
            },
            Some("two_profiles_one_empty")
        ))
        .await,
        Ok(()),
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn modpack_switch() {
    assert_matches!(
        actual_main(get_args(
            SubCommands::Modpack {
                subcommand: Some(ModpackSubCommands::Switch {
                    modpack_name: Some("MR Fabulously Optimised".to_owned())
                })
            },
            Some("two_modpacks_cfactive")
        ))
        .await,
        Ok(()),
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn remove_fail() {
    assert_matches!(
        actual_main(get_args(
            SubCommands::Remove {
                mod_names: vec![
                    "starlght (fabric)".to_owned(),
                    "incendum".to_owned(),
                    "sodum".to_owned(),
                ]
            },
            Some("two_profiles_one_empty")
        ))
        .await,
        Err(_),
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn remove_name() {
    assert_matches!(
        actual_main(get_args(
            SubCommands::Remove {
                mod_names: vec![
                    "scalablelux".to_owned(),
                    "krypton".to_owned(),
                    "lithium".to_owned(),
                ]
            },
            Some("two_profiles_one_empty")
        ))
        .await,
        Ok(()),
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn remove_id() {
    assert_matches!(
        actual_main(get_args(
            SubCommands::Remove {
                mod_names: vec![
                    "Ps1zyz6x".to_owned(),
                    "428912".to_owned(),
                    "caffeinemc/lithium".to_owned(),
                ]
            },
            Some("two_profiles_one_empty")
        ))
        .await,
        Ok(()),
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn remove_slug() {
    // Load the slugs into the config first
    let mut args = get_args(
        SubCommands::List {
            verbose: true,
            markdown: false,
        },
        Some("two_profiles_one_empty"),
    );
    assert_matches!(actual_main(args.clone()).await, Ok(()));

    args.subcommand = SubCommands::Remove {
        mod_names: vec![
            "scalablelux".to_owned(),
            "krypton".to_owned(),
            "lithium".to_owned(),
        ],
    };
    assert_matches!(actual_main(args).await, Ok(()));
}

#[tokio::test(flavor = "multi_thread")]
async fn delete_profile() {
    assert_matches!(
        actual_main(get_args(
            SubCommands::Profile {
                subcommand: Some(ProfileSubCommands::Delete {
                    profile_name: Some("Profile Two".to_owned()),
                    switch_to: None
                })
            },
            Some("two_profiles_one_empty")
        ))
        .await,
        Ok(()),
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn delete_modpack() {
    assert_matches!(
        actual_main(get_args(
            SubCommands::Modpack {
                subcommand: Some(ModpackSubCommands::Delete {
                    modpack_name: Some("MR Fabulously Optimised".to_owned()),
                    switch_to: None
                })
            },
            Some("two_modpacks_cfactive")
        ))
        .await,
        Ok(()),
    );
}
