//! Asks a mod's program what the mod adds to the game. That is in Rust, so the
//! program has to run for it: once, when it is built, and outside of the game.
//! What it says goes into the `.krs` file, so that the game knows a mod's blocks
//! without running anything of it.

use wasmi::errors::LinkerError;
use wasmi::{Caller, Config, Engine, Linker, Memory, Module, Store, Val};

/// More steps than any mod needs to say what there is. One that never ends stops
/// there.
const MOST_STEPS: u64 = 200_000_000;

/// Why the program has not said it, in its own words if it had some.
#[derive(Default)]
struct Said {
    panic: Option<String>,
}

/// Gives what the program says of the mod, or why it does not.
pub(crate) fn describe(program: &[u8]) -> Result<String, String> {
    let mut config = Config::default();
    config.consume_fuel(true);
    let engine = Engine::new(&config);
    let module = Module::new(&engine, program).map_err(|error| error.to_string())?;
    let mut store = Store::new(&engine, Said::default());
    store
        .set_fuel(MOST_STEPS)
        .map_err(|error| error.to_string())?;
    let linker = imports(&engine, &module).map_err(|error| error.to_string())?;
    let program = linker
        .instantiate_and_start(&mut store, &module)
        .map_err(|error| error.to_string())?;

    let missing = "it has no function with #[kubers_mod::main]";
    let describe = program
        .get_typed_func::<(), i32>(&store, "kubers_describe")
        .map_err(|_| missing.to_owned())?;
    let buffer = program
        .get_typed_func::<i32, i32>(&store, "kubers_buffer")
        .map_err(|_| missing.to_owned())?;
    let memory = program
        .get_memory(&store, "memory")
        .ok_or_else(|| missing.to_owned())?;

    let said = describe.call(&mut store, ()).and_then(|length| {
        let at = buffer.call(&mut store, length)?;
        Ok((at, length))
    });
    match said {
        Ok((at, length)) => text(memory, &store, at, length)
            .ok_or_else(|| "what it says of itself is no text".to_owned()),
        Err(error) => Err(match (store.data_mut().panic.take(), store.get_fuel()) {
            (Some(panic), _) => format!("its start function panicked: {panic}"),
            (None, Ok(0)) => "its start function does not come to an end".to_owned(),
            (None, _) => format!("its start function failed: {error}"),
        }),
    }
}

/// There is no game to call yet. What says why the program panics is there, and so
/// is the log.
fn imports(engine: &Engine, module: &Module) -> Result<Linker<Said>, LinkerError> {
    let mut linker = Linker::new(engine);
    for import in module.imports() {
        let Some(takes) = import.ty().func() else {
            continue;
        };
        let name = import.name().to_owned();
        let gives = takes.results().len();
        linker.func_new(
            import.module(),
            import.name(),
            takes.clone(),
            move |mut caller, given, results| {
                match name.as_str() {
                    "panicked_" => {
                        let panic = told(&caller, given);
                        caller.data_mut().panic = panic;
                    }
                    // It says so again when the game starts it.
                    "log_" => (),
                    _ => {
                        let why = "it asks for something of the game, which is not there yet: \
                                   the start function only says what the mod adds";
                        caller.data_mut().panic = Some(why.to_owned());
                        return Err(wasmi::Error::new(why));
                    }
                }
                for result in results.iter_mut().take(gives) {
                    *result = Val::I32(0);
                }
                Ok(())
            },
        )?;
    }
    Ok(linker)
}

/// The text that a call comes with: where it is and how long, and there its own
/// length first.
fn told(caller: &Caller<'_, Said>, given: &[Val]) -> Option<String> {
    let [Val::I32(at), Val::I32(length)] = given else {
        return None;
    };
    let memory = caller.get_export("memory")?.into_memory()?;
    text(memory, caller, at.checked_add(4)?, length.checked_sub(4)?)
}

fn text(memory: Memory, store: impl wasmi::AsContext, at: i32, length: i32) -> Option<String> {
    let (at, length) = (usize::try_from(at).ok()?, usize::try_from(length).ok()?);
    let bytes = memory.data(&store).get(at..at.checked_add(length)?)?;
    String::from_utf8(bytes.to_vec()).ok()
}
