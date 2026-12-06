use crate::types::ReportRecord;
use soroban_sdk::{symbol_short, Address, Env};

pub fn emit_anchor(env: &Env, analyst: &Address, record: &ReportRecord) {
    env.events()
        .publish((symbol_short!("anchor"), analyst.clone()), record.clone());
}
