//! Sandboxed deterministic author scripts. No host I/O or system clock.
use super::{Error, error, identifier, roll_seed};
use rhai::{
    AST, Dynamic, Engine, EvalAltResult, ImmutableString, Map, Scope,
    packages::{
        ArithmeticPackage, BasicArrayPackage, BasicIteratorPackage, BasicMapPackage,
        BasicStringPackage, LogicPackage, Package,
    },
};
use std::{
    collections::BTreeMap,
    sync::{
        Arc, OnceLock,
        atomic::{AtomicU64, Ordering},
    },
};

const SCRIPT_LIMIT: usize = 16 * 1024;
const STRING_LIMIT: usize = 4096;
const MAP_LIMIT: usize = 256;
const DATA_LIMIT: usize = 64 * 1024;
pub(super) const CALL_LIMIT: usize = 4096;
pub(super) const SETTLE_LIMIT: usize = 16;

rhai::def_package! {
    StoryPackage(lib):ArithmeticPackage,BasicStringPackage,BasicIteratorPackage,BasicArrayPackage,BasicMapPackage,LogicPackage {}
}
fn engine() -> Engine {
    static PACKAGE: OnceLock<StoryPackage> = OnceLock::new();
    let mut e = Engine::new_raw();
    PACKAGE
        .get_or_init(StoryPackage::new)
        .register_into_engine(&mut e);
    e.set_max_operations(10_000)
        .set_max_call_levels(16)
        .set_max_expr_depths(32, 32)
        .set_max_variables(128)
        .set_max_functions(32)
        .set_max_string_size(STRING_LIMIT)
        .set_max_array_size(256)
        .set_max_map_size(MAP_LIMIT)
        .set_allow_shadowing(false);
    // No LanguageCorePackage (which exposes blocking sleep and other host functions).
    // Dynamic eval and arbitrary debug/print output are not part of this language.
    e.disable_symbol("eval")
        .disable_symbol("print")
        .disable_symbol("debug");
    e
}
fn validate_map(vars: &BTreeMap<String, String>) -> Result<(), Error> {
    if vars.len() > MAP_LIMIT
        || vars.iter().map(|(k, v)| k.len() + v.len()).sum::<usize>() > DATA_LIMIT
    {
        return Err(error("script variable budget exceeded"));
    }
    for value in vars.values() {
        if value.len() > STRING_LIMIT {
            return Err(error("script variable string exceeds limit"));
        }
    }
    Ok(())
}
fn source_map(vars: &BTreeMap<String, String>) -> Result<Map, Error> {
    validate_map(vars)?;
    let mut result = Map::new();
    for (key, value) in vars {
        let scalar = if value == "true" {
            Dynamic::from(true)
        } else if value == "false" {
            Dynamic::from(false)
        } else {
            match value.parse::<i64>() {
                Ok(i) if i.to_string() == *value => Dynamic::from(i),
                _ => Dynamic::from(value.clone()),
            }
        };
        result.insert(key.as_str().into(), scalar);
    }
    Ok(result)
}
fn output_map(vars: Map) -> Result<BTreeMap<String, String>, Error> {
    let mut result = BTreeMap::new();
    for (key, value) in vars {
        if !identifier(key.as_str()) {
            return Err(error("invalid script variable identifier"));
        }
        let text = if let Ok(v) = value.as_int() {
            v.to_string()
        } else if let Ok(v) = value.as_bool() {
            v.to_string()
        } else if let Some(v) = value.try_cast::<ImmutableString>() {
            v.to_string()
        } else {
            return Err(error(
                "persistent script variables must be integer, boolean or string",
            ));
        };
        result.insert(key.to_string(), text);
    }
    validate_map(&result)?;
    Ok(result)
}
#[derive(Debug, Clone)]
pub(super) struct Script(Arc<AST>);
impl Script {
    pub(super) fn compile(source: &str) -> Result<Self, Error> {
        if source.trim().is_empty() || source.len() > SCRIPT_LIMIT {
            return Err(error("script is empty or exceeds 16384 bytes"));
        }
        let e = engine();
        let mut scope = Scope::new();
        scope.push("vars", Map::new());
        let ast = e
            .compile_with_scope(&scope, source)
            .map_err(|err| error(format!("script syntax: {err}")))?;
        Ok(Self(Arc::new(ast)))
    }
    pub(super) fn run(
        &self,
        vars: &BTreeMap<String, String>,
        random: u64,
    ) -> Result<(BTreeMap<String, String>, u64), Error> {
        let mut e = engine();
        let seed = Arc::new(AtomicU64::new(random));
        let rng = Arc::clone(&seed);
        e.register_fn(
            "roll",
            move |sides: i64| -> Result<i64, Box<EvalAltResult>> {
                if !(2..=1_000_000).contains(&sides) {
                    return Err("roll sides must be between 2 and 1000000".into());
                }
                let mut state = rng.load(Ordering::Relaxed);
                let value = roll_seed(&mut state, sides as u32);
                rng.store(state, Ordering::Relaxed);
                Ok(value as i64)
            },
        );
        let mut scope = Scope::new();
        scope.push("vars", source_map(vars)?);
        e.run_ast_with_scope(&mut scope, &self.0)
            .map_err(|err| error(format!("script error: {err}")))?;
        let map = scope
            .get_value::<Map>("vars")
            .ok_or_else(|| error("script vars must be a map"))?;
        Ok((output_map(map)?, seed.load(Ordering::Relaxed)))
    }
}
