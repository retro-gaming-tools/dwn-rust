//! Finds the code in an image by following it from what is certainly code.
//!
//! Starts at the entry point and the exports, and adds anything that looks like
//! a pointer to code: base relocations, values stored in data sections, and
//! immediates in the code already found. Follows branches and calls, and reads
//! the jump tables behind indirect jumps.

use crate::pe::Image;
use iced_x86::{Code, Decoder, DecoderOptions, FlowControl, Instruction, Mnemonic, OpKind, Register};
use std::collections::{BTreeMap, BTreeSet, HashSet};

#[derive(Default)]
pub struct Report {
    pub instructions: BTreeMap<u32, Instruction>,
    /// Real function entries: called, exported, or pointed at and not inside other code.
    pub functions: BTreeSet<u32>,
    /// Addresses inside functions that a pointer might reach.
    pub entries: BTreeSet<u32>,
    pub jump_tables: BTreeMap<u32, Vec<u32>>,
    pub unresolved_jumps: Vec<u32>,
    pub invalid: Vec<u32>,
    pub mnemonics: BTreeMap<Mnemonic, usize>,
}

fn decode_at(image: &Image, address: u32) -> Option<Instruction> {
    let offset = address.checked_sub(image.base)? as usize;
    let bytes = image.memory.get(offset..(offset + 16).min(image.memory.len()))?;
    let mut decoder = Decoder::with_ip(32, bytes, address as u64, DecoderOptions::NONE);
    Some(decoder.decode())
}

/// True if code at this address decodes cleanly for a few instructions.
fn plausible_code(image: &Image, mut address: u32) -> bool {
    for _ in 0..4 {
        let Some(instruction) = decode_at(image, address) else { return false };
        if instruction.code() == Code::INVALID || !image.is_code(address) {
            return false;
        }
        match instruction.flow_control() {
            FlowControl::Return | FlowControl::UnconditionalBranch | FlowControl::IndirectBranch => return true,
            _ => address += instruction.len() as u32,
        }
    }
    true
}

/// Values in data that point into code, with where each lies.
fn pointers_in_data(image: &Image) -> Vec<(u32, u32)> {
    let mut found = Vec::new();
    for section in image.sections.iter().filter(|s| !s.executable) {
        // At every byte, not every fourth (from Z's copy): packed records put
        // a code pointer at any offset. Dungeon Keeper 2's menu tables hold
        // their callbacks at 2-byte offsets.
        for address in section.start..section.end.saturating_sub(3) {
            if let Some(value) = image.u32_at(address) {
                if image.is_code(value) {
                    found.push((address, value));
                }
            }
        }
    }
    found
}

/// The table of a `jmp [index*4+table]` or `call [index*4+table]`.
fn table_base(instruction: &Instruction) -> Option<u32> {
    let indexed = (0..instruction.op_count()).any(|operand| instruction.op_kind(operand) == OpKind::Memory)
        && instruction.memory_index_scale() == 4
        && instruction.memory_base() == Register::None
        && instruction.memory_index() != Register::None;
    let flow = matches!(instruction.flow_control(), FlowControl::IndirectBranch | FlowControl::IndirectCall);
    (indexed && flow).then(|| instruction.memory_displacement32())
}

/// Reads a table behind `jmp [index*4+table]`, which the compiler lays out as
/// consecutive pointers. It ends at the first value that isn't code.
///
/// An index that never is 0 lets the compiler put the table's base before its
/// first pointer, inside the code in front of it, as MSVC's `memcpy` does with
/// `jmp [eax*4+table]` for eax from 1 to 3. So a few leading values that aren't
/// code are skipped. (From Z's copy; Dungeon Keeper 2's `memmove` needs it.)
fn read_jump_table(image: &Image, table: u32) -> Vec<u32> {
    read_jump_table_until(image, table, u32::MAX)
}

/// The same, ending before `limit`, where another table starts. Discworld
/// Noir's table for `jmp [eax*4+0x47f1dc]` (0x415ff1) has no end marker and
/// is followed by the call table at 0x47f5e4: read on, its function pointers
/// were taken for case labels, which get no entry, and a call through it
/// found no code.
fn read_jump_table_until(image: &Image, table: u32, limit: u32) -> Vec<u32> {
    let mut targets = Vec::new();
    let mut at = table;
    for _ in 0..3 {
        if image.u32_at(at).is_some_and(|value| !image.is_code(value)) {
            at += 4;
        }
    }
    while let Some(value) = image.u32_at(at) {
        if at >= limit || !image.is_code(value) || targets.len() >= 1024 {
            break;
        }
        targets.push(value);
        at += 4;
    }
    targets
}

struct Walk<'a> {
    image: &'a Image,
    slots: BTreeSet<u32>,
    report: Report,
    work: Vec<u32>,
    candidates: Vec<u32>,
    called: BTreeSet<u32>,
    pointed: BTreeSet<u32>,
    /// Where each value that points into code lies (data and relocations).
    pointer_places: BTreeMap<u32, Vec<u32>>,
}

pub fn discover(image: &Image) -> Report {
    let exports = image.exports.iter().map(|e| e.address).filter(|&a| image.is_code(a));
    let mut work: Vec<u32> = exports.collect();
    if image.entry != 0 {
        work.push(image.entry);
    }
    let mut places: Vec<(u32, u32)> = image.relocated.iter().filter_map(|&at| image.u32_at(at).map(|value| (at, value))).filter(|&(_, v)| image.is_code(v)).collect();
    places.extend(pointers_in_data(image));
    let candidates: Vec<u32> = places.iter().map(|&(_, value)| value).collect();
    let mut pointer_places: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    for (at, value) in places {
        pointer_places.entry(value).or_default().push(at);
    }
    let called = work.iter().copied().collect();
    let slots = image.imports.iter().map(|i| i.slot).collect();
    let mut walk = Walk { image, slots, report: Report::default(), work, candidates, called, pointed: BTreeSet::new(), pointer_places };

    let mut seen: HashSet<u32> = HashSet::new();
    loop {
        while let Some(address) = walk.work.pop() {
            walk.follow(address);
        }
        let Some(candidate) = walk.candidates.pop() else { break };
        if !seen.insert(candidate) {
            continue;
        }
        if walk.report.instructions.contains_key(&candidate) {
            walk.pointed.insert(candidate);
        } else if plausible_code(image, candidate) {
            walk.pointed.insert(candidate);
            walk.work.push(candidate);
        }
    }
    walk.finish()
}

impl Walk<'_> {
    /// Case labels and addresses inside functions also look like pointers, so a
    /// pointed-at address only counts as an entry if nothing jumps or falls into it.
    fn finish(mut self) -> Report {
        self.trim_jump_tables();
        let mut inside: HashSet<u32> = HashSet::new();
        for (&address, instruction) in &self.report.instructions {
            let next = address + instruction.len() as u32;
            match instruction.flow_control() {
                FlowControl::UnconditionalBranch => {
                    inside.insert(instruction.near_branch_target() as u32);
                }
                FlowControl::ConditionalBranch => {
                    inside.insert(instruction.near_branch_target() as u32);
                    inside.insert(next);
                }
                FlowControl::Next | FlowControl::Call | FlowControl::IndirectCall | FlowControl::Interrupt => {
                    inside.insert(next);
                }
                _ => {}
            }
        }
        let cases: HashSet<u32> = self.report.jump_tables.values().flatten().copied().collect();
        inside.extend(&cases);
        let pointed = self.pointed.iter().copied().filter(|address| !inside.contains(address));
        let functions: BTreeSet<u32> = self.called.iter().copied().chain(pointed).collect();
        // Anything else pointed at may still be reached through a pointer, so it
        // gets an entry for indirect calls, without splitting the code around it.
        // A case label gets one too when a pointer to it lies outside every jump
        // table: Noir's movie decoder reaches places in its unrolled loops through
        // tables of its own (0x477110 to 0x477270) that discovery can't read as
        // jump tables, and some of those places are case labels as well.
        let tables: Vec<(u32, u32)> = self.report.jump_tables.iter().filter_map(|(address, targets)| {
            let base = table_base(self.report.instructions.get(address)?)?;
            // Up to three leading values are skipped when the table is read.
            Some((base, base + (targets.len() as u32 + 3) * 4))
        }).collect();
        let in_a_table = |at: u32| tables.iter().any(|&(start, end)| (start..end).contains(&at));
        let pointed_from_elsewhere = |address: &u32| self.pointer_places.get(address).is_some_and(|places| places.iter().any(|&at| !in_a_table(at)));
        // A table that code also reads into a register, as Noir's decoder does
        // with `mov ebp, [ecx*4+0x477150]` and a later `jmp ebp`, lets its values
        // go anywhere: each of them gets an entry, case label or not. Such a table
        // runs from its base to the next indexed table's, at most 4 KB.
        let indexed_base = |instruction: &Instruction| {
            let memory = (0..instruction.op_count()).any(|operand| instruction.op_kind(operand) == OpKind::Memory);
            let base = instruction.memory_displacement32();
            (memory && instruction.memory_index() != Register::None && self.image.u32_at(base).is_some() && !self.image.is_code(base)).then_some(base)
        };
        let all_bases: BTreeSet<u32> = self.report.instructions.values().filter_map(indexed_base).collect();
        let read_tables: Vec<(u32, u32)> = self.report.instructions.values()
            .filter(|instruction| !matches!(instruction.flow_control(), FlowControl::IndirectBranch | FlowControl::IndirectCall))
            .filter_map(indexed_base)
            .collect::<BTreeSet<u32>>()
            .into_iter()
            .map(|base| (base, all_bases.range(base + 1..).next().copied().unwrap_or(u32::MAX).min(base + 0x1000)))
            .collect();
        let in_a_read_table = |address: &u32| self.pointer_places.get(address).is_some_and(|places| places.iter().any(|&at| read_tables.iter().any(|&(start, end)| (start..end).contains(&at))));
        self.report.entries = self.pointed.iter().copied().filter(|a| !functions.contains(a) && (!cases.contains(a) || pointed_from_elsewhere(a) || in_a_read_table(a))).collect();
        self.report.functions = functions;
        self.report
    }

    /// Ends each jump table where the next table indexed by a `jmp` or `call`
    /// starts (any scale), now that all of them are known. What was read past it was
    /// followed as code already, which does no harm.
    fn trim_jump_tables(&mut self) {
        // Any indexed table starts one, whatever its scale: Noir's movie
        // decoder jumps through `jmp [eax+eax+0x477110]` (0x417255) into its
        // unrolled loops, right after a scale-4 table that was read on into it.
        let any_table = |instruction: &Instruction| {
            let indexed = (0..instruction.op_count()).any(|operand| instruction.op_kind(operand) == OpKind::Memory) && instruction.memory_index() != Register::None;
            let flow = matches!(instruction.flow_control(), FlowControl::IndirectBranch | FlowControl::IndirectCall);
            (indexed && flow && self.image.u32_at(instruction.memory_displacement32()).is_some()).then(|| instruction.memory_displacement32())
        };
        let bases: BTreeSet<u32> = self.report.instructions.values().filter_map(any_table).collect();
        for (address, targets) in self.report.jump_tables.iter_mut() {
            let Some(base) = self.report.instructions.get(address).and_then(table_base) else { continue };
            if let Some(&limit) = bases.range(base + 1..).next() {
                let trimmed = read_jump_table_until(self.image, base, limit);
                if !trimmed.is_empty() {
                    *targets = trimmed;
                }
            }
        }
    }

    fn is_import(&self, instruction: &Instruction) -> bool {
        instruction.memory_base() == Register::None
            && instruction.memory_index() == Register::None
            && self.slots.contains(&instruction.memory_displacement32())
    }

    fn follow(&mut self, start: u32) {
        let image = self.image;
        let mut address = start;
        loop {
            if self.report.instructions.contains_key(&address) || !image.is_code(address) {
                return;
            }
            let Some(instruction) = decode_at(image, address) else { return };
            if instruction.code() == Code::INVALID {
                self.report.invalid.push(address);
                return;
            }
            self.report.instructions.insert(address, instruction);
            *self.report.mnemonics.entry(instruction.mnemonic()).or_default() += 1;
            for operand in 0..instruction.op_count() {
                if instruction.op_kind(operand) == OpKind::Immediate32 && image.is_code(instruction.immediate32()) {
                    self.candidates.push(instruction.immediate32());
                }
            }
            let next = address + instruction.len() as u32;
            match instruction.flow_control() {
                FlowControl::Next | FlowControl::Interrupt | FlowControl::IndirectCall | FlowControl::Exception | FlowControl::XbeginXabortXend => address = next,
                FlowControl::ConditionalBranch => {
                    self.work.push(instruction.near_branch_target() as u32);
                    address = next;
                }
                FlowControl::UnconditionalBranch => address = instruction.near_branch_target() as u32,
                FlowControl::Call => {
                    let target = instruction.near_branch_target() as u32;
                    if image.is_code(target) {
                        self.called.insert(target);
                        self.work.push(target);
                    }
                    address = next;
                }
                FlowControl::IndirectBranch => {
                    if !self.is_import(&instruction) {
                        self.jump_table(address, &instruction);
                    }
                    return;
                }
                _ => return,
            }
        }
    }

    fn jump_table(&mut self, address: u32, instruction: &Instruction) {
        let targets = if instruction.op0_kind() == OpKind::Memory && instruction.memory_index_scale() == 4 {
            read_jump_table(self.image, instruction.memory_displacement32())
        } else {
            Vec::new()
        };
        if targets.is_empty() {
            self.report.unresolved_jumps.push(address);
        } else {
            self.work.extend(&targets);
            self.report.jump_tables.insert(address, targets);
        }
    }
}
