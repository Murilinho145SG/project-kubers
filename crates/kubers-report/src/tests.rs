use kubers_core::{
    Crash, Culprit, Demand, Finding, Guest, Loader, ModId, ModRef, Problem, Remedy, Side, Source,
};
use kubers_version::{Scheme, VersionRange};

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

fn demand(name: &str, versions: &str) -> Demand {
    let by = ModRef {
        id: ModId::new(name),
        name: name.into(),
        version: "1".into(),
        source: Source {
            file: format!("{name}.jar"),
            inside: Vec::new(),
        },
    };
    Demand {
        by,
        range: range(versions),
    }
}

fn missing(demands: Vec<Demand>, blocked: usize) -> Diagnosis {
    let problem = Problem::Missing {
        id: ModId::new("create"),
        demands,
        remedy: Remedy::Install(range("[6.0,7.0)")),
        blocked,
    };
    Diagnosis {
        checked: 20,
        problems: vec![problem],
        warnings: Vec::new(),
    }
}

#[test]
fn a_missing_mod_reads_as_instructions() {
    let diagnosis = missing(vec![demand("Create Addons", "[6.0,)")], 14);
    assert_eq!(
        render(&diagnosis, &environment(), Language::Portuguese),
        "\
Minecraft 1.21.1 · NeoForge 21.1.224 · 20 mods

O jogo não vai abrir por causa de 1 problema:

✗ Falta instalar o mod \"create\"
  • Create Addons precisa de: 6.0 ou mais nova
  Outros 14 mods não carregam só por causa disso.
  → Baixe \"create\", versão: 6.0 ou mais nova, mas anterior a 7.0
    https://modrinth.com/mods?q=create
"
    );
}

#[test]
fn long_lists_are_cut_short() {
    let demands = (0..8)
        .map(|index| demand(&format!("m{index}"), "[6.0,)"))
        .collect();
    let text = render(&missing(demands, 0), &environment(), Language::English);
    assert!(
        text.contains("m4 needs") && !text.contains("m5 needs"),
        "{text}"
    );
    assert!(text.contains("and 3 more"), "{text}");
}

#[test]
fn ranges_are_put_in_words() {
    for (scheme, text, words) in [
        (Scheme::Maven, "[1.2]", "1.2"),
        (Scheme::Maven, "(1.2,)", "newer than 1.2"),
        (Scheme::Maven, "(,2]", "up to 2"),
        (Scheme::Maven, "[1],[3,)", "1; or 3 or newer"),
        (Scheme::Maven, "*", "any version"),
        (
            Scheme::Fabric,
            "~1.20",
            "1.20 or newer, but older than 1.21",
        ),
    ] {
        let range = VersionRange::parse(scheme, text).unwrap();
        assert_eq!(phrases::versions(&english::English, &range), words);
    }
}

#[test]
fn the_language_follows_the_locale() {
    assert_eq!(Language::from_locale("pt_BR.UTF-8"), Language::Portuguese);
    assert_eq!(Language::from_locale("de_DE"), Language::English);
}

#[test]
fn a_suspect_is_shown_as_one() {
    let culprit = |name: &str, inside: &[&str]| Culprit {
        id: ModId::new(name),
        name: name.into(),
        source: Some(Source {
            file: format!("{name}.jar"),
            inside: inside.iter().map(|&jar| jar.into()).collect(),
        }),
    };
    let crash = Crash {
        findings: vec![Finding::Suspect {
            main: culprit("OmegaConfig", &["inner.jar"]),
            surfaced_in: Some(culprit("Architectury", &[])),
        }],
        technical: Some("a.B: c".into()),
    };
    assert_eq!(
        render_crash(&crash, Language::Portuguese),
        "\
O jogo fechou por causa de um erro:

✗ Principal suspeito: OmegaConfig
  Arquivo: OmegaConfig.jar (vem dentro dele)
  O erro apareceu em Architectury, mas foi OmegaConfig que o chamou
  → Se foi a primeira vez, tente abrir de novo: pode ter sido passageiro
  → Se continuar, atualize OmegaConfig.jar ou remova-o para confirmar

  Detalhe técnico: a.B: c
"
    );
}

#[test]
fn not_knowing_is_admitted() {
    let text = render_crash(&Crash::default(), Language::English);
    assert!(text.contains("could not be told"), "{text}");
}

#[test]
fn memory_is_shown_in_gigabytes() {
    for (limit, shown) in [(16000, "15.6 GB"), (4096, "4 GB"), (2560, "2.5 GB")] {
        let findings = vec![Finding::OutOfMemory { limit: Some(limit) }];
        let text = render_crash(
            &Crash {
                findings,
                technical: None,
            },
            Language::English,
        );
        assert!(text.contains(shown), "{text}");
    }
}

#[test]
fn mods_that_could_not_be_made_ready_are_told_in_the_players_language() {
    let report = render_not_loaded("cannot download x", Language::Portuguese);
    assert!(report.contains("internet") && report.contains("cannot download x"));
}

#[test]
fn fabrics_api_goes_by_the_name_it_has_for_neoforge() {
    let mut diagnosis = missing(vec![demand("Tech Reborn", "[0,)")], 0);
    if let Problem::Missing { id, .. } = &mut diagnosis.problems[0] {
        *id = ModId::new("fabric_api");
    }
    let text = render(&diagnosis, &environment(), Language::Portuguese);
    assert!(text.contains("\"Forgified Fabric API\""), "{text}");
    assert!(text.contains("?q=Forgified+Fabric+API"), "{text}");
}

#[test]
fn a_game_with_mods_of_two_kinds_names_both() {
    let environment = Environment {
        guest: Some(Guest {
            loader: Loader::Fabric,
            version: "0.19.5".into(),
        }),
        ..environment()
    };
    let text = render(&missing(Vec::new(), 0), &environment, Language::English);
    assert!(
        text.contains("NeoForge 21.1.224 + Fabric · 20 mods"),
        "{text}"
    );
}
