use kubers_core::{Guest, Loader, Mod, Side, Source, UnreadableJar};
use kubers_version::Scheme;

use super::*;

fn environment() -> Environment {
    Environment {
        minecraft: "1.21.1".into(),
        loader: Loader::NeoForge,
        loader_version: "21.1.224".into(),
        guest: None,
        side: Side::Client,
        waivers: Vec::new(),
    }
}

fn range(text: &str) -> VersionRange {
    VersionRange::parse(Scheme::Maven, text).unwrap()
}

fn dependency(id: &str, versions: &str, kind: DependencyKind) -> Dependency {
    Dependency {
        id: ModId::new(id),
        range: range(versions),
        kind,
        side: None,
    }
}

/// A mod in a jar of its own, needing what is listed.
fn module(id: &str, version: &str, needs: &[(&str, &str)]) -> Mod {
    Mod {
        id: ModId::new(id),
        name: id.to_uppercase(),
        version: version.into(),
        loader: Loader::NeoForge,
        source: Source {
            file: format!("{id}-{version}.jar"),
            inside: Vec::new(),
        },
        provides: Vec::new(),
        dependencies: needs
            .iter()
            .map(|(id, versions)| dependency(id, versions, DependencyKind::Required))
            .collect(),
        side: None,
    }
}

fn check(mods: Vec<Mod>) -> Diagnosis {
    diagnose(
        ModFolder {
            mods,
            ..ModFolder::default()
        },
        &environment(),
    )
}

fn ids(demands: &[Demand]) -> Vec<&str> {
    demands.iter().map(|demand| demand.by.id.as_str()).collect()
}

#[test]
fn mods_that_fit_together_raise_nothing() {
    let diagnosis = check(vec![
        module(
            "create",
            "6.0.8",
            &[("minecraft", "[1.21,1.21.1)"), ("neoforge", "[21.1.200,)")],
        ),
        module("addon", "1", &[("create", "[6.0,)")]),
    ]);
    assert_eq!(
        diagnosis,
        Diagnosis {
            checked: 2,
            ..Diagnosis::default()
        }
    );
}

#[test]
fn a_cascade_is_one_problem() {
    let diagnosis = check(vec![
        module("a", "1", &[("library", "[2,)")]),
        module("b", "1", &[("library", "[3,)")]),
        module("c", "1", &[("a", "[1,)")]),
        module("d", "1", &[("c", "[1,)"), ("b", "[1,)")]),
        module("bystander", "1", &[]),
    ]);
    let [
        Problem::Missing {
            id,
            demands,
            remedy,
            blocked,
        },
    ] = diagnosis.problems.as_slice()
    else {
        panic!("{diagnosis:?}");
    };
    assert_eq!(id.as_str(), "library");
    assert_eq!(ids(demands), ["a", "b"]);
    assert_eq!(*remedy, Remedy::Install(range("[3,)")));
    assert_eq!(*blocked, 2);
}

#[test]
fn mods_needing_each_other_do_not_go_round_forever() {
    let diagnosis = check(vec![
        module("a", "1", &[("b", "[1,)"), ("gone", "[1,)")]),
        module("b", "1", &[("a", "[1,)")]),
    ]);
    assert!(matches!(
        diagnosis.problems[..],
        [Problem::Missing { blocked: 1, .. }]
    ));
}

#[test]
fn the_version_advised_pleases_every_mod() {
    let diagnosis = check(vec![
        module("create", "5.1", &[]),
        module("new", "1", &[("create", "[6.0,)")]),
        module("careful", "1", &[("create", "[5.0,7.0)")]),
    ]);
    let [
        Problem::WrongVersion {
            placement,
            demands,
            remedy,
            ..
        },
    ] = &diagnosis.problems[..]
    else {
        panic!("{diagnosis:?}");
    };
    assert_eq!(*placement, Placement::TooOld);
    assert_eq!(ids(demands), ["new"]);
    assert_eq!(*remedy, Remedy::Install(range("[6.0,7.0)")));
}

#[test]
fn mods_that_cannot_agree_are_all_named() {
    let diagnosis = check(vec![
        module("create", "5.1", &[]),
        module("new", "1", &[("create", "[6.0,)")]),
        module("old", "1", &[("create", "[5.0,6.0)")]),
    ]);
    let [
        Problem::WrongVersion {
            demands, remedy, ..
        },
    ] = &diagnosis.problems[..]
    else {
        panic!("{diagnosis:?}");
    };
    assert_eq!(*remedy, Remedy::NoneFits);
    assert_eq!(ids(demands), ["new", "old"]);
}

#[test]
fn an_optional_mod_matters_only_when_present() {
    let mut user = module("user", "1", &[]);
    user.dependencies = vec![dependency("extra", "[2,)", DependencyKind::Optional)];
    assert!(check(vec![user.clone()]).problems.is_empty());
    let diagnosis = check(vec![user, module("extra", "1", &[])]);
    assert!(matches!(
        diagnosis.problems[..],
        [Problem::WrongVersion { .. }]
    ));
}

#[test]
fn needs_of_the_other_side_do_not_count() {
    let mut client_only = module("a", "1", &[("gone", "[1,)")]);
    client_only.dependencies[0].side = Some(Side::Server);
    assert!(check(vec![client_only]).problems.is_empty());
}

#[test]
fn mods_for_another_minecraft_are_gathered() {
    let diagnosis = check(vec![
        module("a", "1", &[("minecraft", "[1.20,1.21)")]),
        module("b", "1", &[("minecraft", "[1.20.1]")]),
    ]);
    let [
        Problem::WrongPlatform {
            platform, demands, ..
        },
    ] = &diagnosis.problems[..]
    else {
        panic!("{diagnosis:?}");
    };
    assert_eq!(*platform, Platform::Minecraft);
    assert_eq!(ids(demands), ["a", "b"]);
}

#[test]
fn a_mod_for_the_wrong_loader_explains_who_misses_it() {
    let folder = ModFolder {
        mods: vec![module("addon", "1", &[("create", "[6,)")])],
        foreign: vec![ForeignJar {
            file: "create-fabric.jar".into(),
            loaders: vec![Loader::Fabric],
            ids: vec![ModId::new("create")],
        }],
        ..ModFolder::default()
    };
    let diagnosis = diagnose(folder, &environment());
    let [Problem::ForeignLoader { needed_by, .. }] = &diagnosis.problems[..] else {
        panic!("{diagnosis:?}");
    };
    assert_eq!(needed_by[0].id.as_str(), "addon");
}

#[test]
fn incompatible_mods_clash_only_in_the_versions_named() {
    let mut hater = module("hater", "1", &[]);
    hater.dependencies = vec![dependency(
        "rival",
        "[1,2)",
        DependencyKind::Incompatible { reason: None },
    )];
    let with = |version| check(vec![hater.clone(), module("rival", version, &[])]).problems;
    assert!(matches!(with("1.5")[..], [Problem::Incompatible { .. }]));
    assert!(with("2.0").is_empty());
}

#[test]
fn the_newest_copy_wins_and_only_loose_copies_are_reported() {
    let mut bundled = module("library", "1.10", &[]);
    bundled.source = Source {
        file: "addon.jar".into(),
        inside: vec!["library.jar".into()],
    };
    let needy = module("addon", "1", &[("library", "[1.10,)")]);
    let diagnosis = check(vec![module("library", "1.9", &[]), bundled, needy]);
    assert_eq!((diagnosis.problems.len(), diagnosis.warnings.len()), (0, 0));

    let twice = check(vec![module("m", "1.9", &[]), module("m", "1.10", &[])]);
    let [Warning::Duplicate { used, ignored }] = &twice.warnings[..] else {
        panic!("{twice:?}")
    };
    assert_eq!(
        (used.version.as_str(), ignored[0].as_str()),
        ("1.10", "m-1.9.jar")
    );
}

#[test]
fn a_mod_answers_to_the_names_it_provides() {
    let mut api = module("fabric-api", "1", &[]);
    api.provides = vec![ModId::new("fabric")];
    assert!(
        check(vec![api, module("a", "1", &[("fabric", "[1,)")])])
            .problems
            .is_empty()
    );
}

#[test]
fn the_most_damaging_problem_comes_first() {
    let folder = ModFolder {
        mods: vec![
            module("a", "1", &[("lonely", "[1,)")]),
            module("b", "1", &[("popular", "[1,)")]),
            module("c", "1", &[("popular", "[1,)")]),
        ],
        unreadable: vec![UnreadableJar {
            file: "x.jar".into(),
            reason: "damaged".into(),
        }],
        ..ModFolder::default()
    };
    let diagnosis = diagnose(folder, &environment());
    assert!(
        matches!(&diagnosis.problems[0], Problem::Missing { id, .. } if id.as_str() == "popular")
    );
    assert_eq!(diagnosis.problems.len(), 3);
}

#[test]
fn dependencies_the_player_waived_do_not_count() {
    let mut environment = environment();
    environment.waivers = vec![Waiver {
        of: ModId::new("a"),
        on: ModId::new("gone"),
    }];
    let folder = |id| ModFolder {
        mods: vec![module(id, "1", &[("gone", "[1,)")])],
        ..ModFolder::default()
    };
    assert_eq!(diagnose(folder("a"), &environment).problems.len(), 0);
    assert_eq!(diagnose(folder("b"), &environment).problems.len(), 1);
}

#[test]
fn monocle_lets_iris_run_on_embeddium() {
    let mut iris = module("iris", "1.8", &[("sodium", "[0.6,)")]);
    iris.dependencies.push(dependency(
        "embeddium",
        "[0.0.1,)",
        DependencyKind::Incompatible { reason: None },
    ));
    let mut mods = vec![iris, module("embeddium", "1.0", &[])];
    assert_eq!(check(mods.clone()).problems.len(), 2);
    mods.push(module("monocle", "0.2", &[]));
    assert_eq!(check(mods).problems.len(), 0);
}

#[test]
fn fabric_loads_no_mod_from_inside_one_that_is_left_out() {
    let place = |mut each: Mod, file: &str, inside: &[&str]| {
        each.source = Source {
            file: file.into(),
            inside: inside.iter().map(|&jar| jar.into()).collect(),
        };
        each
    };
    let mods = || {
        vec![
            place(module("api", "1.0", &[]), "old.jar", &[]),
            place(module("part", "9.0", &[]), "old.jar", &["part.jar"]),
            place(module("api", "2.0", &[]), "new.jar", &[]),
            place(module("part", "1.0", &[]), "new.jar", &["part.jar"]),
        ]
    };
    let parts = |loader| {
        let environment = Environment {
            loader,
            ..environment()
        };
        let mut mods = mods();
        for each in &mut mods {
            each.loader = loader;
        }
        select(mods, &environment)
            .into_iter()
            .map(|each| each.version)
            .collect::<Vec<_>>()
    };
    assert_eq!(parts(Loader::Fabric), ["2.0", "1.0"]);
    assert_eq!(parts(Loader::NeoForge), ["2.0", "9.0"]);
}

/// `NeoForge` with Fabric mods beside its own.
fn mixed() -> Environment {
    Environment {
        guest: Some(Guest {
            loader: Loader::Fabric,
            version: "0.19.5".into(),
        }),
        ..environment()
    }
}

fn fabric(mut each: Mod) -> Mod {
    each.loader = Loader::Fabric;
    each
}

#[test]
fn fabric_mods_beside_neoforges_need_the_port_of_their_api() {
    let check = |mods| {
        let folder = ModFolder {
            mods,
            ..ModFolder::default()
        };
        diagnose(folder, &mixed()).problems
    };
    let part = ("fabric_transfer_api_v1", "[5,)");
    let mods = vec![
        module("powah", "7", &[("neoforge", "[21.1,)")]),
        fabric(module("energy", "5", &[part, ("fabric_api", "[0.1,)")])),
        fabric(module("reborn", "6", &[])),
        fabric(module("drawers", "5", &[part])),
    ];
    let problems = check(mods.clone());
    let [Problem::Missing { id, demands, .. }] = &problems[..] else {
        panic!("{problems:?}");
    };
    assert_eq!(id.as_str(), "fabric_api");
    assert_eq!(ids(demands), ["drawers", "energy", "reborn"]);

    let api = module("fabric_api", "0.155", &[]);
    let part = module("fabric_transfer_api_v1", "8", &[]);
    assert_eq!(check([mods, vec![api, part]].concat()).len(), 0);
}

#[test]
fn a_mod_there_for_both_loaders_is_taken_from_the_installed_one() {
    let mods = vec![
        fabric(module("library", "2.0", &[])),
        module("library", "1.0", &[]),
    ];
    let selected = select(mods, &mixed());
    assert_eq!(selected.len(), 1);
    assert_eq!(selected[0].loader, Loader::NeoForge);
}

#[test]
fn a_loader_version_is_accepted_when_no_mod_asks_for_another() {
    let mods = [
        module("xaero", "26", &[("neoforge", "[21.0.16-beta,21.5)")]),
        module("backpacks", "3", &[("neoforge", "[21.1.3-beta,)")]),
        module("plain", "1", &[("other", "[9,)")]),
        fabric(module("sodium", "1", &[("neoforge", "[99,)")])),
    ];
    let accepts = |version| accept(&mods, Loader::NeoForge, version);
    assert!(accepts("21.1.3-beta"));
    assert!(!accepts("21.1.2-beta"));
    assert!(!accepts("21.5"));
}
