use kubers_core::{Dependency, DependencyKind, Holder, Loader, ModRef, Platform};
use kubers_version::{Scheme, VersionRange};

use super::*;

/// Explains the crash of a player's game, as most are.
fn explain(report: &CrashReport, mods: &[Mod], holders: &ClassHolders) -> Crash {
    super::explain(report, mods, holders, Side::Client)
}

fn module(id: &str, needs: &[&str]) -> Mod {
    Mod {
        id: ModId::new(id),
        name: id.to_uppercase(),
        version: "1".into(),
        loader: Loader::NeoForge,
        source: Source {
            file: format!("{id}.jar"),
            inside: Vec::new(),
        },
        provides: Vec::new(),
        dependencies: needs
            .iter()
            .map(|id| Dependency {
                id: ModId::new(*id),
                range: VersionRange::any(Scheme::Maven),
                kind: DependencyKind::Required,
                side: None,
            })
            .collect(),
        side: None,
    }
}

fn holder(class: &str, id: &str, has_class: bool) -> (String, Holder) {
    let Mod {
        id,
        name,
        version,
        source,
        ..
    } = module(id, &[]);
    (
        class.to_owned(),
        Holder {
            holder: ModRef {
                id,
                name,
                version,
                source,
            },
            has_class,
        },
    )
}

fn report(error: &str) -> CrashReport {
    CrashReport::parse(&format!(
        "---- Minecraft Crash Report ----\n// Oops.\n\nTime: now\nDescription: Test\n\n{error}\n\n\n\
         A detailed walkthrough of the error, its code path and all known details is as follows:\n"
    ))
}

fn only(crash: Crash) -> Finding {
    let [finding] = <[Finding; 1]>::try_from(crash.findings).unwrap();
    finding
}

fn ids(culprits: &[Culprit]) -> Vec<&str> {
    culprits.iter().map(|each| each.id.as_str()).collect()
}

#[test]
fn loading_errors_are_grouped_by_what_is_missing() {
    let report = report(
        "net.neoforged.fml.ModLoadingException: Loading errors encountered:
\t- Naturalist (naturalist) has failed to load correctly
\t  java.lang.NoClassDefFoundError: net/neoforged/neoforge/registries/DataPackRegistryEvent$NewRegistry
\t- TerraBlender (terrablender) has failed to load correctly
\t  java.lang.NoClassDefFoundError: net/neoforged/neoforge/registries/DataPackRegistryEvent$NewRegistry
\t- More Culling (moreculling) has failed to load correctly
\t  java.lang.NoClassDefFoundError: me/shedaniel/autoconfig/serializer/ConfigSerializer

\tat net.neoforged.fml.ModLoader.waitForFuture(ModLoader.java:253) ~[loader-12.0.0.jar:12.0] {}",
    );
    let crash = explain(&report, &[], &ClassHolders::new());
    let [
        Finding::OtherPlatformVersion { platform, mods },
        Finding::MissingLibrary {
            library,
            is_known: true,
            used_by,
        },
    ] = crash.findings.as_slice()
    else {
        panic!("{crash:?}");
    };
    assert_eq!(*platform, Platform::Loader(Loader::NeoForge));
    assert_eq!(ids(mods), ["naturalist", "terrablender"]);
    assert_eq!(
        (library.as_str(), ids(used_by)),
        ("Cloth Config API", vec!["moreculling"])
    );
}

fn section(message: &str) -> CrashReport {
    CrashReport::parse(&format!(
        "Description: Mod loading failures have occurred\n\na.B: Mod loading has failed\n\n\n\
         A detailed walkthrough\n\n-- Mod loading issue for: speedlight --\nDetails:\n\
         \tMod file: /mods/speedlight.jar\n\tFailure message: {message}\n\t\t\n\
         \tMod version: 1.0.0\n\tException message: <No associated exception found>\n",
    ))
}

#[test]
fn dependencies_the_loader_misses_are_told_apart_from_old_ones() {
    let mods = [module("speedlight", &[])];
    for (now, expected) in [("21.1.224", Some("21.1.224")), ("not installed", None)] {
        let report = section(&format!(
            "Mod speedlight requires neoforge 21.1.251 or above\n\t\tCurrently, neoforge is {now}"
        ));
        let finding = only(explain(&report, &mods, &ClassHolders::new()));
        let Finding::TooOldOrMissing {
            id,
            at_least,
            installed,
            needed_by,
        } = finding
        else {
            panic!("{finding:?}")
        };
        assert_eq!((id.as_str(), at_least.as_str()), ("neoforge", "21.1.251"));
        assert_eq!(
            (installed.as_deref(), needed_by.name.as_str()),
            (expected, "SPEEDLIGHT")
        );
    }
}

#[test]
fn other_issues_keep_the_loaders_words() {
    let finding = only(explain(
        &section("It broke\n\t\tbadly"),
        &[],
        &ClassHolders::new(),
    ));
    assert!(
        matches!(finding, Finding::FailedToLoad { message, .. } if message == "It broke\nbadly")
    );
}

#[test]
fn a_library_used_wrongly_is_not_the_suspect() {
    let report = report(
        "java.lang.IllegalStateException: Mod 'architectury' is not available!
\tat TRANSFORMER/architectury@13/dev.architectury.Hooks.when(Hooks.java:34) ~[a.jar:?] {}
\tat java.base/java.util.Optional.orElseThrow(Optional.java:403) ~[?:?] {re:mixin}
\tat TRANSFORMER/minecraft@1.21.1/net.minecraft.client.Minecraft.handler$bjb000$omegaconfig$onReturn(Minecraft.java:9020) ~[c.jar:?] {}
\tat TRANSFORMER/minecraft@1.21.1/net.minecraft.client.main.Main.main(Main.java:214) ~[c.jar:?] {pl:mixin:APP:x.json:M from mod bystander}",
    );
    let mut mods = vec![
        module("architectury", &[]),
        module("omegaconfig", &[]),
        module("bystander", &[]),
    ];
    let Finding::Suspect {
        main,
        surfaced_in: None,
    } = only(explain(&report, &mods, &ClassHolders::new()))
    else {
        panic!()
    };
    assert_eq!(main.id.as_str(), "architectury");

    mods.extend(["a", "b", "c"].map(|id| module(id, &["architectury"])));
    let Finding::Suspect {
        main,
        surfaced_in: Some(library),
    } = only(explain(&report, &mods, &ClassHolders::new()))
    else {
        panic!()
    };
    assert_eq!(
        (main.id.as_str(), library.id.as_str()),
        ("omegaconfig", "architectury")
    );
}

#[test]
fn frames_without_a_module_are_traced_by_their_class() {
    let report = report(
        "java.lang.RuntimeException: outer\n\tat net.minecraft.Game.run(Game.java:1)\n\
         Caused by: java.lang.NullPointerException: inner\n\tat com.a.Thing.go(Thing.java:2)\n\t... 3 more",
    );
    assert!(report.classes().contains("com.a.Thing"));
    let holders = ClassHolders::from([holder("com.a.Thing", "a", true)]);
    let crash = explain(&report, &[], &holders);
    assert_eq!(
        crash.technical.as_deref(),
        Some("java.lang.NullPointerException: inner")
    );
    assert!(matches!(only(crash), Finding::Suspect { main, .. } if main.id.as_str() == "a"));
}

#[test]
fn mods_built_against_each_others_other_versions_are_told() {
    let report = report(
        "java.lang.NoSuchMethodError: 'void com.lib.Api.call(int)'\n\tat com.a.Thing.go(Thing.java:2)",
    );
    let holders = ClassHolders::from([
        holder("com.a.Thing", "a", true),
        holder("com.lib.Api", "lib", true),
    ]);
    let Finding::OtherModVersion { with, mods } = only(explain(&report, &[], &holders)) else {
        panic!()
    };
    assert_eq!((with.id.as_str(), ids(&mods)), ("lib", vec!["a"]));
}

#[test]
fn errors_in_game_code_only_name_who_changed_it() {
    let report = report(
        "java.lang.NullPointerException: x\n\
         \tat TRANSFORMER/minecraft@1/net.minecraft.A.b(A.java:1) ~[c:?] {pl:mixin:APP:x.json:M from mod a,pl:mixin:A}",
    );
    let changed = |mods: &[Mod]| explain(&report, mods, &ClassHolders::new());
    assert!(
        matches!(only(changed(&[module("a", &[])])), Finding::ChangedGameCode { by } if by.len() == 1)
    );
    assert!(changed(&[]).findings.is_empty());
}

#[test]
fn mixins_that_do_not_apply_name_their_mod() {
    let report = report(
        "java.lang.RuntimeException: Mixin transformation failed\n\tat a.B.c(B.java)\n\
         Caused by: org.spongepowered.asm.mixin.transformer.throwables.MixinTransformerError: An unexpected critical error was encountered\n\tat a.B.c(B.java)\n\
         Caused by: org.spongepowered.asm.mixin.injection.throwables.InjectionError: Critical injection failure: Callback x in a.mixins.json:FooMixin from mod broken failed injection check\n\tat a.B.c(B.java)",
    );
    let finding = only(explain(
        &report,
        &[module("broken", &[])],
        &ClassHolders::new(),
    ));
    assert!(matches!(finding, Finding::FailedMixin { by } if by.id.as_str() == "broken"));
}

#[test]
fn a_ticking_entity_leads_to_its_mod() {
    let mut text = String::from(
        "Description: Ticking entity\n\njava.lang.NullPointerException: x\n\tat net.minecraft.A.b(A.java)\n\n\
         A detailed walkthrough\n\n-- Entity being ticked --\nDetails:\n",
    );
    text.push_str("\tEntity Type: zoo:giraffe (com.zoo.Giraffe)\n\tEntity ID: 7\n");
    let finding = only(explain(
        &CrashReport::parse(&text),
        &[module("zoo", &[])],
        &ClassHolders::new(),
    ));
    assert!(matches!(finding, Finding::BrokenThing { thing, .. } if thing == "zoo:giraffe"));
}

#[test]
fn trouble_with_the_setup_accuses_no_mod() {
    let mut memory =
        report("java.lang.OutOfMemoryError: Java heap space\n\tat com.a.Thing.go(T.java)");
    memory.memory_limit = Some(2048);
    let holders = ClassHolders::from([holder("com.a.Thing", "a", true)]);
    assert_eq!(
        only(explain(&memory, &[], &holders)),
        Finding::OutOfMemory { limit: Some(2048) }
    );

    let output = "[main/INFO]: hi\nException in thread \"main\" java.lang.UnsupportedClassVersionError: \
        net/minecraft/client/main/Main has been compiled by a more recent version of the Java Runtime \
        (class file version 69.0), this version of the Java Runtime only recognizes class file versions up to 65.0\n\
        \tat java.base/java.lang.ClassLoader.defineClass1(Native Method)\n";
    let report = CrashReport::parse_output(output).unwrap();
    assert_eq!(
        only(explain(&report, &[], &ClassHolders::new())),
        Finding::OldJava { needed: 25 }
    );
}

#[test]
fn the_memory_limit_is_read_from_the_report() {
    let text = "Description: x\n\na.B: y\n\nA detailed walkthrough\n\
        \tMemory: 2086464664 bytes (1989 MiB) / 4362076160 bytes (4160 MiB) up to 16777216000 bytes (16000 MiB)\n";
    assert_eq!(CrashReport::parse(text).memory_limit, Some(16000));
}

#[test]
fn errors_caught_by_the_launcher_are_read() {
    let output = "SEVERE: Exception caught from launcher.\n\
        java.lang.reflect.InvocationTargetException\n\tat a.B.c(B.java)\n\
        Caused by: java.lang.UnsupportedOperationException: Could not detect the libraries folder\n\
        \tat a.B.c(B.java)\n\t... 6 more\nINFO: Exiting with 1\n";
    let report = CrashReport::parse_output(output).unwrap();
    assert_eq!(
        explain(&report, &[], &ClassHolders::new())
            .technical
            .as_deref(),
        Some("java.lang.UnsupportedOperationException: Could not detect the libraries folder")
    );
}

#[test]
fn every_mod_that_fabric_could_not_start_is_named() {
    let failed = |id: &str| {
        format!(
            "java.lang.RuntimeException: Could not execute entrypoint stage 'main' due to errors, \
             provided by '{id}' at 'some.{id}.Main'!"
        )
    };
    let report = report(&format!(
        "{}
\tat net.fabricmc.loader.impl.FabricLoaderImpl.invokeEntrypoints(FabricLoaderImpl.java:409)
\tSuppressed: {}
\t\tat net.fabricmc.loader.impl.FabricLoaderImpl.invokeEntrypoints(FabricLoaderImpl.java:409)
\tCaused by: java.lang.NoClassDefFoundError: net/lib/Thing
\t\tat some.b.Main.onInitialize(Main.java:5)
\t\t... 7 more
\tSuppressed: {}
\t\tat net.fabricmc.loader.impl.FabricLoaderImpl.invokeEntrypoints(FabricLoaderImpl.java:409)
\tCaused by: org.spongepowered.asm.mixin.injection.throwables.InjectionError: x.json:Y from mod d failed
\t\t... 7 more
Caused by: java.lang.IllegalStateException: no config
\tat some.a.Main.onInitialize(Main.java:9)
\t... 7 more",
        failed("a"),
        failed("b"),
        failed("c")
    ));
    assert_eq!(report.chain.len(), 2);
    let mods = ["a", "b", "c", "d"].map(|id| module(id, &[]));
    let findings = explain(&report, &mods, &ClassHolders::new()).findings;
    let [
        Finding::FailedToLoad { by, message },
        Finding::MissingLibrary { used_by, .. },
        // The one started then is not the one with the broken mixin.
        Finding::FailedMixin { by: mixin },
    ] = &findings[..]
    else {
        panic!("{findings:?}");
    };
    assert_eq!((by.id.as_str(), ids(used_by)), ("a", vec!["b"]));
    assert_eq!(message, "IllegalStateException: no config");
    assert_eq!(mixin.id.as_str(), "d");
}

#[test]
fn a_mod_built_with_another_loader_version_is_told_even_when_it_is_gone() {
    let text = "java.lang.AbstractMethodError: Receiver class lib.a.Perms$$Lambda/0x01 does not \
        define or inherit an implementation of the resolved method 'abstract java.lang.Object \
        resolve(java.util.UUID)' of interface net.neoforged.neoforge.Node$Resolver.\n\
        \tat TRANSFORMER/neoforge@1/net.neoforged.neoforge.Handler.get(Handler.java:41) ~[?:?] {}\n\
        \tat TRANSFORMER/a_lib@1/lib.a.Perms.get(Perms.java:42) ~[?:?] {}";
    let text = format!(
        "Description: Test\n\n{text}\n\nA detailed walkthrough of the error\n\n\tMod List: \n\
         \t\ta_lib.jar      |A Lib        |a_lib        |1      |Manifest: none\n\tFML: 1\n"
    );
    let report = CrashReport::parse(&text);
    assert!(report.classes().contains("lib.a.Perms"));
    let there = ClassHolders::from([holder("lib.a.Perms", "a", true)]);
    for (mods, holders, id, is_there) in [
        (vec![module("a", &[])], there, "a", true),
        (Vec::new(), ClassHolders::new(), "a_lib", false),
    ] {
        let Finding::OtherPlatformVersion { platform, mods } =
            only(explain(&report, &mods, &holders))
        else {
            panic!()
        };
        assert_eq!(platform, Platform::Loader(Loader::NeoForge));
        assert_eq!(ids(&mods), [id]);
        assert_eq!(mods[0].source.is_some(), is_there);
    }
}

#[test]
fn code_for_players_on_a_server_is_told_with_the_mod_it_is_in() {
    let report = CrashReport::parse(
        "Description: Mod loading failures have occurred\n\na.B: Mod loading has failed\n\n\n\
         A detailed walkthrough\n\n-- Mod loading issue for: kubers_bridge --\nDetails:\n\
         \tCaused by 0: java.lang.RuntimeException: Could not execute entrypoint stage 'main' due \
         to errors, provided by 'farm' at 'some.Farm'!\n\t\tat a.B.c(B.java:1)\n\n\
         \tMod file: /kubers_bridge.jar\n\tFailure message: kubers failed\n\tMod version: 1\n\
         \tException message: java.lang.ClassNotFoundException: net.minecraft.client.player.LocalPlayer\n",
    );
    let mods = [module("farm", &[])];
    let on = |side| only(super::explain(&report, &mods, &ClassHolders::new(), side));
    let Finding::ClientOnly { mods: found } = on(Side::Server) else {
        panic!("{:?}", on(Side::Server));
    };
    assert_eq!(ids(&found), ["farm"]);
    // A player's game has all of that, so there the version is wrong.
    assert!(matches!(
        on(Side::Client),
        Finding::OtherPlatformVersion { .. }
    ));
}
