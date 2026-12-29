//! A mod's program. One that has an error is stopped, and starts afresh the next
//! time it is needed, from what it last gave to be kept.
//!
//! What it calls, and what is called of it, is the other half of `kubers-mod`,
//! and the same as with Java (`Running.java` in `kubers-krs`).

use std::time::{Duration, Instant};

use wasmi::{
    Caller, Config, Engine, Extern, Instance, Linker, Memory, Module, Store, StoreLimits,
    StoreLimitsBuilder, TypedFunc, TypedResumableCall, WasmParams, WasmResults,
};

use super::calls;
use super::event::Event;
use super::reach::Reach;
use super::wire::{Reader, Wrong};

/// Goes up with every change that programs built before could not live with.
const REVISION: i32 = 3;
/// How long a program may take, without what the engine does for it.
const LIMIT: Duration = Duration::from_secs(5);
/// Steps until the time is looked at, which takes some milliseconds.
const STEPS: u64 = 5_000_000;
/// The most memory that a program gets.
const MEMORY: usize = 256 << 20;

/// Why a program is of no use any more.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    CannotStart,
    Error,
    TooSlow,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Failure {
    pub(super) kind: Kind,
    /// In the words of the program, if it had some.
    pub(super) why: String,
}

/// What a program has around it while it runs.
#[derive(Debug)]
pub(super) struct Host {
    /// Nothing while it starts, for there is no world for it yet.
    pub(super) reach: Option<Reach>,
    /// What it wrote down for those who look into it, until that is told.
    pub(super) log: Vec<String>,
    /// What comes with the last answer.
    pub(super) reply: Vec<u8>,
    /// What it has answered to what it was asked.
    pub(super) answered: Vec<u8>,
    pub(super) panic: Option<String>,
    /// The time that went to what it called.
    called: Duration,
    limits: StoreLimits,
}

/// One that has been started.
struct Running {
    instance: Instance,
    store: Store<Host>,
    memory: Memory,
    buffer: TypedFunc<i32, i32>,
    tell: TypedFunc<i32, i32>,
    save: TypedFunc<(), i32>,
}

pub(super) struct Program {
    /// The program as it is run, once it has been needed.
    module: Option<Module>,
    bytes: Vec<u8>,
    running: Option<Running>,
    kept: Vec<u8>,
}

impl Program {
    /// `kept` is what it gave when the world was last open.
    pub(super) fn new(bytes: Vec<u8>, kept: Vec<u8>) -> Self {
        Self {
            module: None,
            bytes,
            running: None,
            kept,
        }
    }

    /// Starts the program, unless it runs already.
    pub(super) fn start(&mut self, log: &mut Vec<String>) -> Result<(), Failure> {
        self.running(log).map(drop)
    }

    fn running(&mut self, log: &mut Vec<String>) -> Result<&mut Running, Failure> {
        if self.running.is_none() {
            let module = if let Some(module) = &self.module {
                module
            } else {
                let module = compile(&self.bytes).map_err(|error| Failure {
                    kind: Kind::CannotStart,
                    why: error.to_string(),
                })?;
                self.bytes = Vec::new();
                self.module.insert(module)
            };
            self.running = Some(Running::start(module, &self.kept, log)?);
        }
        // It was put there right above.
        self.running.as_mut().ok_or_else(|| Failure {
            kind: Kind::CannotStart,
            why: "it did not start".to_owned(),
        })
    }

    /// Tells the program what happened, and gives whether it did anything, and
    /// what it has to say to that.
    pub(super) fn tell(
        &mut self,
        reach: Reach,
        event: &Event,
        log: &mut Vec<String>,
    ) -> Result<Option<Vec<u8>>, Failure> {
        let running = self.running(log)?;
        running.store.data_mut().reach = Some(reach);
        running.store.data_mut().answered = Vec::new();
        let told = running.guarded(Kind::Error, |running, clock| {
            running.hand(&event.about, clock)?;
            clock.call(&mut running.store, running.tell, event.kind)
        });
        let host = running.store.data_mut();
        host.reach = None;
        log.append(&mut host.log);
        let answered = std::mem::take(&mut host.answered);
        match told {
            Ok(did) => Ok((did != 0).then_some(answered)),
            Err(failure) => {
                self.running = None;
                Err(failure)
            }
        }
    }

    /// What is to be kept with the world, or nothing when there is nothing newer
    /// than what was given last.
    pub(super) fn save(&mut self) -> Result<Option<&[u8]>, Failure> {
        let Some(running) = &mut self.running else {
            return Ok(None);
        };
        let saved = running.guarded(Kind::Error, |running, clock| {
            let length = clock.call(&mut running.store, running.save, ())?;
            let at = clock.call(&mut running.store, running.buffer, length)?;
            let bytes = part(running.memory.data(&running.store), at, length);
            bytes.map(<[u8]>::to_vec).ok_or_else(nonsense)
        });
        match saved {
            Ok(saved) => {
                self.kept = saved;
                Ok(Some(&self.kept))
            }
            Err(failure) => {
                self.running = None;
                Err(failure)
            }
        }
    }
}

fn compile(bytes: &[u8]) -> Result<Module, wasmi::Error> {
    let mut config = Config::default();
    config.consume_fuel(true);
    Module::new(&Engine::new(&config), bytes)
}

fn nonsense() -> wasmi::Error {
    wasmi::Error::new("it says what makes no sense")
}

fn part(memory: &[u8], at: i32, length: i32) -> Option<&[u8]> {
    // Addresses beyond the first half are negative as they come.
    let at = usize::try_from(at.cast_unsigned()).ok()?;
    let length = usize::try_from(length.cast_unsigned()).ok()?;
    memory.get(at..at.checked_add(length)?)
}

/// Ends what takes too long.
struct Clock {
    begun: Instant,
    has_passed: bool,
}

impl Clock {
    /// Calls a function of the program, which is looked after every so many
    /// steps.
    fn call<P: WasmParams, R: WasmResults>(
        &mut self,
        store: &mut Store<Host>,
        function: TypedFunc<P, R>,
        given: P,
    ) -> Result<R, wasmi::Error> {
        store.set_fuel(STEPS)?;
        let mut call = function.call_resumable(&mut *store, given)?;
        loop {
            call = match call {
                TypedResumableCall::Finished(result) => return Ok(result),
                TypedResumableCall::HostTrap(trap) => {
                    return Err(wasmi::Error::new(trap.host_error().to_string()));
                }
                TypedResumableCall::OutOfFuel(paused) => {
                    let spent = self.begun.elapsed();
                    if spent.saturating_sub(store.data().called) > LIMIT {
                        self.has_passed = true;
                        return Err(wasmi::Error::new("it took too long"));
                    }
                    store.set_fuel(STEPS.max(paused.required_fuel()))?;
                    paused.resume(&mut *store)?
                }
            };
        }
    }
}

impl Running {
    fn start(module: &Module, kept: &[u8], log: &mut Vec<String>) -> Result<Self, Failure> {
        let host = Host {
            reach: None,
            log: Vec::new(),
            reply: Vec::new(),
            answered: Vec::new(),
            panic: None,
            called: Duration::ZERO,
            limits: StoreLimitsBuilder::new().memory_size(MEMORY).build(),
        };
        let mut store = Store::new(module.engine(), host);
        store.limiter(|host| &mut host.limits);
        let failed = |error: wasmi::Error| Failure {
            kind: Kind::CannotStart,
            why: error.to_string(),
        };
        let mut running = Self::load(module, store).map_err(failed)?;
        let started = running.guarded(Kind::CannotStart, |running, clock| {
            // Asked for by name here, for they are called only once.
            let instance = running.instance;
            let program = &mut running.store;
            let revision = instance.get_typed_func::<(), i32>(&*program, "kubers_revision")?;
            let revision = clock.call(program, revision, ())?;
            if revision != REVISION {
                let age = if revision > REVISION {
                    "a newer"
                } else {
                    "an older"
                };
                return Err(wasmi::Error::new(format!(
                    "it was built for {age} kubers ({revision}, not {REVISION})"
                )));
            }
            let start = instance.get_typed_func::<(), ()>(&*program, "kubers_start")?;
            clock.call(program, start, ())?;
            if !kept.is_empty() {
                running.hand(kept, clock)?;
                let program = &mut running.store;
                let load = instance.get_typed_func::<(), ()>(&*program, "kubers_load")?;
                clock.call(program, load, ())?;
            }
            Ok(())
        });
        log.append(&mut running.store.data_mut().log);
        started.map(|()| running)
    }

    fn load(module: &Module, mut store: Store<Host>) -> Result<Self, wasmi::Error> {
        // Some programs run something while they are being made.
        store.set_fuel(STEPS)?;
        let instance = imports(module)?.instantiate_and_start(&mut store, module)?;
        let memory = instance.get_memory(&store, "memory");
        Ok(Self {
            memory: memory.ok_or_else(|| wasmi::Error::new("it has no memory"))?,
            buffer: instance.get_typed_func(&store, "kubers_buffer")?,
            tell: instance.get_typed_func(&store, "kubers_tell")?,
            save: instance.get_typed_func(&store, "kubers_save")?,
            instance,
            store,
        })
    }

    /// Leaves bytes where the program takes them from.
    fn hand(&mut self, bytes: &[u8], clock: &mut Clock) -> Result<(), wasmi::Error> {
        let length = i32::try_from(bytes.len()).map_err(|_| nonsense())?;
        let at = clock.call(&mut self.store, self.buffer, length)?;
        let at = usize::try_from(at.cast_unsigned()).map_err(|_| nonsense())?;
        let memory = self.memory.write(&mut self.store, at, bytes);
        memory.map_err(|_| nonsense())
    }

    fn guarded<T>(
        &mut self,
        kind: Kind,
        does: impl FnOnce(&mut Self, &mut Clock) -> Result<T, wasmi::Error>,
    ) -> Result<T, Failure> {
        let host = self.store.data_mut();
        (host.panic, host.called) = (None, Duration::ZERO);
        let mut clock = Clock {
            begun: Instant::now(),
            has_passed: false,
        };
        does(self, &mut clock).map_err(|error| {
            if clock.has_passed {
                return Failure {
                    kind: Kind::TooSlow,
                    why: format!("it took more than {} seconds", LIMIT.as_secs()),
                };
            }
            let panic = self.store.data_mut().panic.take();
            Failure {
                kind,
                why: panic.unwrap_or_else(|| error.to_string()),
            }
        })
    }
}

/// What the program can call.
fn imports(module: &Module) -> Result<Linker<Host>, wasmi::Error> {
    const FROM: &str = "kubers";
    let mut linker = Linker::new(module.engine());
    linker.func_wrap(FROM, "reply", |mut caller: Caller<'_, Host>, at: i32| {
        let memory = memory_of(&caller)?;
        let reply = std::mem::take(&mut caller.data_mut().reply);
        let at = usize::try_from(at.cast_unsigned()).map_err(|_| nonsense())?;
        let written = memory.write(&mut caller, at, &reply);
        written.map_err(|_| nonsense())
    })?;
    for import in module.imports() {
        let name = import.name();
        // What is not found here, the program cannot start without.
        let Some(call) = calls::find(name).filter(|_| import.module() == FROM) else {
            continue;
        };
        let does = move |mut caller: Caller<'_, Host>, at: i32, length: i32| {
            let begun = Instant::now();
            let memory = memory_of(&caller)?;
            let request = part(memory.data(&caller), at, length);
            let request = request.ok_or_else(nonsense)?.to_vec();
            let host = caller.data_mut();
            let answer = call(host, &mut Reader(&request));
            host.called += begun.elapsed();
            answer.map_err(|Wrong(why)| wasmi::Error::new(why))
        };
        linker.func_wrap(FROM, name, does)?;
    }
    Ok(linker)
}

fn memory_of(caller: &Caller<'_, Host>) -> Result<Memory, wasmi::Error> {
    let memory = caller.get_export("memory").and_then(Extern::into_memory);
    memory.ok_or_else(nonsense)
}
