#![allow(warnings)]
use recomp_runtime::Cpu;
use super::*;

pub fn f_00457760(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457760); }
 let mut pc: u32 = 0x457760;
 loop { match pc {
 0x457760 => {
  { let v: u32 = 0x47da42u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x45776f); f_0043e9ec(cpu);
  { let v: u32 = 0x47da5fu32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x45777e); f_0043e9ec(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00458700(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x458700); }
 let mut pc: u32 = 0x458700;
 loop { match pc {
 0x457a3f => {
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.ecx); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xa8u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(1))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.eax, 0x2du32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4581ac; continue; }
  pc = 0x457a60; continue;
 }
 0x457a60 => {
  { let v: u32 = cpu.r32(0x47d61cu32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  cpu.poll(); pc = cpu.eax; continue;
 }
 0x4581ac => {
  { let v: u32 = 0xffffffbeu32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0xfu32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x458401; continue; }
  pc = 0x4581b8; continue;
 }
 0x4581b8 => {
  { let v: u32 = cpu.r32(0x47d5ccu32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  cpu.poll(); pc = cpu.eax; continue;
 }
 0x458401 => {
  { let v: u32 = 0xffffff7eu32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x12u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x458735; continue; }
  pc = 0x458410; continue;
 }
 0x458410 => {
  { let v: u32 = cpu.r32(0x47d50cu32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  cpu.poll(); pc = cpu.eax; continue;
 }
 0x458700 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x458707); f_00457948(cpu);
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.edx); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x2u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xa8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
 }
 0x458735 => {
  { let v: u32 = 0x47da9cu32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x458744); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
 }
 0x45874a => {
  { cpu.sub32(cpu.ecx, 0x0u32); }
  if (cpu.sf == cpu.of) { pc = 0x4587a2; continue; }
  pc = 0x45874f; continue;
 }
 0x45874f => {
  { cpu.sub32(cpu.ecx, 0x0u32); }
  if (cpu.sf == cpu.of) { pc = 0x4587a2; continue; }
  pc = 0x458754; continue;
 }
 0x458754 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47d846u32; cpu.edx = v; }
  { let v = 0x84bu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47d82bu32; cpu.push(v); }
  cpu.push(0x45876c); f_00442884(cpu);
  { let v: u32 = 0x47d846u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x84bu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47d858u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x45878a); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45879c); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x4587a2; continue;
 }
 0x4587a2 => {
  { cpu.sub32(cpu.ecx, 0x0u32); }
  if (cpu.sf != cpu.of) { pc = 0x4587ac; continue; }
  pc = 0x4587a7; continue;
 }
 0x4587a7 => {
  { cpu.sub32(cpu.ecx, 0x20u32); }
  if (cpu.sf != cpu.of) { pc = 0x4587fa; continue; }
  pc = 0x4587ac; continue;
 }
 0x4587ac => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47d846u32; cpu.edx = v; }
  { let v = 0x84du32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47d82bu32; cpu.push(v); }
  cpu.push(0x4587c4); f_00442884(cpu);
  { let v: u32 = 0x47d846u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x84du32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47d858u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x4587e2); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x4587f4); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x4587fa; continue;
 }
 0x4587fa => {
  { cpu.sub32(cpu.ecx, cpu.r32(0x5bb8a4u32)); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x45880a; continue; }
  pc = 0x458802; continue;
 }
 0x458802 => {
  { let v: u32 = cpu.r32(0xacu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  pc = 0x458816; continue;
 }
 0x45880a => {
  { let v: u32 = cpu.ecx; cpu.w32(0x5bb8a4u32, v); }
  { let v: u32 = cpu.r32(0xacu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  pc = 0x458816; continue;
 }
 0x458816 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x458822; continue; }
  pc = 0x45881a; continue;
 }
 0x45881a => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  cpu.poll(); pc = 0x457a3f; continue;
 }
 0x458822 => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45883f; continue; }
  pc = 0x45882c; continue;
 }
 0x45882c => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x458833); f_00455554(cpu);
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45883f => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47d846u32; cpu.ecx = v; }
  { let v = 0x856u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x47d82bu32; cpu.push(v); }
  cpu.push(0x458857); f_00442884(cpu);
  { let v: u32 = 0x47d846u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x856u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47d858u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x458875); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x458887); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x45882c; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00458735(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x458735); }
 let mut pc: u32 = 0x458735;
 loop { match pc {
 0x457a3f => {
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.ecx); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xa8u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(1))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.eax, 0x2du32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4581ac; continue; }
  pc = 0x457a60; continue;
 }
 0x457a60 => {
  { let v: u32 = cpu.r32(0x47d61cu32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  cpu.poll(); pc = cpu.eax; continue;
 }
 0x4581ac => {
  { let v: u32 = 0xffffffbeu32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0xfu32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x458401; continue; }
  pc = 0x4581b8; continue;
 }
 0x4581b8 => {
  { let v: u32 = cpu.r32(0x47d5ccu32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  cpu.poll(); pc = cpu.eax; continue;
 }
 0x458401 => {
  { let v: u32 = 0xffffff7eu32.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x12u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x458735; continue; }
  pc = 0x458410; continue;
 }
 0x458410 => {
  { let v: u32 = cpu.r32(0x47d50cu32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  cpu.poll(); pc = cpu.eax; continue;
 }
 0x458735 => {
  { let v: u32 = 0x47da9cu32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x458744); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x0u32); }
  if (cpu.sf == cpu.of) { pc = 0x4587a2; continue; }
  pc = 0x45874f; continue;
 }
 0x45874f => {
  { cpu.sub32(cpu.ecx, 0x0u32); }
  if (cpu.sf == cpu.of) { pc = 0x4587a2; continue; }
  pc = 0x458754; continue;
 }
 0x458754 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47d846u32; cpu.edx = v; }
  { let v = 0x84bu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47d82bu32; cpu.push(v); }
  cpu.push(0x45876c); f_00442884(cpu);
  { let v: u32 = 0x47d846u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x84bu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47d858u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x45878a); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45879c); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x4587a2; continue;
 }
 0x4587a2 => {
  { cpu.sub32(cpu.ecx, 0x0u32); }
  if (cpu.sf != cpu.of) { pc = 0x4587ac; continue; }
  pc = 0x4587a7; continue;
 }
 0x4587a7 => {
  { cpu.sub32(cpu.ecx, 0x20u32); }
  if (cpu.sf != cpu.of) { pc = 0x4587fa; continue; }
  pc = 0x4587ac; continue;
 }
 0x4587ac => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47d846u32; cpu.edx = v; }
  { let v = 0x84du32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47d82bu32; cpu.push(v); }
  cpu.push(0x4587c4); f_00442884(cpu);
  { let v: u32 = 0x47d846u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x84du32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47d858u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x4587e2); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x4587f4); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x4587fa; continue;
 }
 0x4587fa => {
  { cpu.sub32(cpu.ecx, cpu.r32(0x5bb8a4u32)); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x45880a; continue; }
  pc = 0x458802; continue;
 }
 0x458802 => {
  { let v: u32 = cpu.r32(0xacu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  pc = 0x458816; continue;
 }
 0x45880a => {
  { let v: u32 = cpu.ecx; cpu.w32(0x5bb8a4u32, v); }
  { let v: u32 = cpu.r32(0xacu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  pc = 0x458816; continue;
 }
 0x458816 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x458822; continue; }
  pc = 0x45881a; continue;
 }
 0x45881a => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  cpu.poll(); pc = 0x457a3f; continue;
 }
 0x458822 => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45883f; continue; }
  pc = 0x45882c; continue;
 }
 0x45882c => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x458833); f_00455554(cpu);
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45883f => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47d846u32; cpu.ecx = v; }
  { let v = 0x856u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x47d82bu32; cpu.push(v); }
  cpu.push(0x458857); f_00442884(cpu);
  { let v: u32 = 0x47d846u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x856u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47d858u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x458875); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x458887); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x45882c; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004591e2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4591e2); }
 let mut pc: u32 = 0x4591e2;
 loop { match pc {
 0x4590e1 => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  cpu.push(0x4590e9); f_00440f70(cpu);
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi).wrapping_add(cpu.edx.wrapping_mul(8))); cpu.eax = v; }
  cpu.push(0x4590f7); f_00440f70(cpu);
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.edx, 0xffffffffu32); }
  if cpu.zf { pc = 0x459109; continue; }
  pc = 0x459101; continue;
 }
 0x459101 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.ecx = v; }
  pc = 0x459159; continue;
 }
 0x459109 => {
  { let v: u32 = 0x18u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edi = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.ecx = v; }
  { let v = cpu.edi; cpu.div32(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x459159; continue; }
  pc = 0x459122; continue;
 }
 0x459122 => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  pc = 0x459124; continue;
 }
 0x459124 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x45914e; continue; }
  pc = 0x459129; continue;
 }
 0x459129 => {
  { cpu.sub32(cpu.eax, 0x5u32); }
  if cpu.zf { pc = 0x459140; continue; }
  pc = 0x45912e; continue;
 }
 0x45912e => {
  { cpu.sub32(cpu.eax, 0x6u32); }
  if cpu.zf { pc = 0x459140; continue; }
  pc = 0x459133; continue;
 }
 0x459133 => {
  { cpu.sub32(cpu.eax, 0x7u32); }
  if cpu.zf { pc = 0x45913b; continue; }
  pc = 0x459138; continue;
 }
 0x459138 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x459143; continue;
 }
 0x45913b => {
  { let v: u32 = cpu.ebx.wrapping_add(0x3u32); cpu.ebx = v; }
  pc = 0x459143; continue;
 }
 0x459140 => {
  { let v: u32 = cpu.ebx.wrapping_add(0x2u32); cpu.ebx = v; }
  pc = 0x459143; continue;
 }
 0x459143 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x459124; continue; }
  pc = 0x45914a; continue;
 }
 0x45914a => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  pc = 0x459159; continue;
 }
 0x45914e => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(1)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.ecx = v; }
  pc = 0x459159; continue;
 }
 0x459159 => {
  { cpu.sub32(cpu.ecx, 0xbu32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4591e2; continue; }
  pc = 0x459162; continue;
 }
 0x459162 => {
  { let v: u32 = cpu.r32(0x47db50u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ecx = v; }
  cpu.poll(); pc = cpu.ecx; continue;
 }
 0x4591e2 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4591f3; continue; }
  pc = 0x4591e9; continue;
 }
 0x4591e9 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x4591f3); f_00444ea8(cpu);
  pc = 0x4591f3; continue;
 }
 0x4591f3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.eax, 0x0u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x459212; continue; }
  pc = 0x4591ff; continue;
 }
 0x4591ff => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = cpu.eax ^ 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x459217; continue;
 }
 0x459212 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x459217; continue;
 }
 0x459217 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 16u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 16u32); cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 16u32); cpu.edx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x459236; continue; }
  pc = 0x459231; continue;
 }
 0x459231 => {
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
  pc = 0x459236; continue;
 }
 0x459236 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff0u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  cpu.push(0x45925d); f_00444ae4(cpu);
  cpu.push(0x459262); f_0045c584(cpu);
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  cpu.push(0x45926a); f_0045c598(cpu);
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45929e; continue; }
  pc = 0x459272; continue;
 }
 0x459272 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  cpu.push(0x45927a); f_0044b5fc(cpu);
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if cpu.zf { pc = 0x45929e; continue; }
  pc = 0x459281; continue;
 }
 0x459281 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x459299; continue; }
  pc = 0x459288; continue;
 }
 0x459288 => {
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x459299; continue; }
  pc = 0x45928f; continue;
 }
 0x45928f => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x459299); f_00444ea8(cpu);
  pc = 0x459299; continue;
 }
 0x459299 => {
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x45929e; continue;
 }
 0x45929e => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4592c7; continue; }
  pc = 0x4592a5; continue;
 }
 0x4592a5 => {
  cpu.push(0x4592aa); f_0044f91c(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if cpu.zf { pc = 0x4592c7; continue; }
  pc = 0x4592b1; continue;
 }
 0x4592b1 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4592c2; continue; }
  pc = 0x4592b8; continue;
 }
 0x4592b8 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x4592c2); f_00444ea8(cpu);
  pc = 0x4592c2; continue;
 }
 0x4592c2 => {
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4592c7; continue;
 }
 0x4592c7 => {
  { let v: u8 = cpu.r8(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x4592e6; continue; }
  pc = 0x4592ce; continue;
 }
 0x4592ce => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0x5c28ccu32.wrapping_add(cpu.eax.wrapping_mul(4)))); }
  if cpu.zf { cpu.poll(); pc = 0x4590e1; continue; }
  pc = 0x4592e1; continue;
 }
 0x4592e1 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  pc = 0x4592e9; continue;
 }
 0x4592e6 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  pc = 0x4592e9; continue;
 }
 0x4592e9 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4592f9; continue; }
  pc = 0x4592f0; continue;
 }
 0x4592f0 => {
  { let v: u32 = cpu.r32(0x5c28ccu32.wrapping_add(cpu.esi.wrapping_mul(4))); cpu.eax = v; }
  pc = 0x459332; continue;
 }
 0x4592f9 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  cpu.push(0x459301); f_0044b5fc(cpu);
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if !cpu.zf { pc = 0x459311; continue; }
  pc = 0x459308; continue;
 }
 0x459308 => {
  { let v: u32 = cpu.r32(0x5c28ccu32.wrapping_add(cpu.esi.wrapping_mul(4))); cpu.eax = v; }
  pc = 0x459332; continue;
 }
 0x459311 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x459321; continue; }
  pc = 0x459318; continue;
 }
 0x459318 => {
  { let v: u32 = cpu.r32(0x5c28ccu32.wrapping_add(cpu.esi.wrapping_mul(4))); cpu.eax = v; }
  pc = 0x459332; continue;
 }
 0x459321 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x45932b); f_00444ea8(cpu);
  { let v: u32 = cpu.r32(0x5c28ccu32.wrapping_add(cpu.esi.wrapping_mul(4))); cpu.eax = v; }
  pc = 0x459332; continue;
 }
 0x459332 => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if !cpu.zf { pc = 0x459344; continue; }
  pc = 0x459339; continue;
 }
 0x459339 => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  cpu.push(0x459344); f_00458f00(cpu);
  pc = 0x459344; continue;
 }
 0x459344 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045b11a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45b11a); }
 let mut pc: u32 = 0x45b11a;
 loop { match pc {
 0x45b05d => {
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 2u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ebx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 3u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(8))); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x7u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x45b11a; continue; }
  pc = 0x45b075; continue;
 }
 0x45b075 => {
  { let v: u32 = cpu.r32(0x47dec0u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  cpu.poll(); pc = cpu.eax; continue;
 }
 0x45b11a => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x48u32); }
  if (cpu.sf == cpu.of) { pc = 0x45b133; continue; }
  pc = 0x45b120; continue;
 }
 0x45b120 => {
  { let v: u32 = cpu.r32(0x5c8184u32); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xb88u32); cpu.eax = v; }
  cpu.poll(); pc = 0x45b05d; continue;
 }
 0x45b133 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045b3e4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45b3e4); }
 let mut pc: u32 = 0x45b3e4;
 loop { match pc {
 0x45b3e4 => {
  { cpu.sub32(cpu.eax, 0x5u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x45b447; continue; }
  pc = 0x45b3ed; continue;
 }
 0x45b3ed => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8180u32, v); }
  { let v: u32 = cpu.r32(0x5c8180u32); cpu.edx = v; }
  pc = 0x45b3f9; continue;
 }
 0x45b3f9 => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x45b443; continue; }
  pc = 0x45b3fd; continue;
 }
 0x45b3fd => {
  { let v: u32 = 0x1u32; cpu.edx = v; }
  pc = 0x45b402; continue;
 }
 0x45b402 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45b443 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.poll(); pc = 0x45b402; continue;
 }
 0x45b447 => {
  { let v: u32 = 0x47df23u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x45b456); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0x5c8180u32); cpu.edx = v; }
  cpu.poll(); pc = 0x45b3f9; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045cf68(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45cf68); }
 let mut pc: u32 = 0x45cf68;
 loop { match pc {
 0x45cf68 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00460026(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460026); }
 let mut pc: u32 = 0x460026;
 loop { match pc {
 0x460026 => {
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00462fd5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x462fd5); }
 let mut pc: u32 = 0x462fd5;
 loop { match pc {
 0x462fd5 => {
  cpu.push(0x462fda); f_0045c584(cpu);
  cpu.push(0x462fdf); f_0045c664(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  cpu.push(0x462fea); f_0044a640(cpu);
  pc = 0x463232; continue;
 }
 0x463232 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00463203(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x463203); }
 let mut pc: u32 = 0x463203;
 loop { match pc {
 0x463203 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x463220; continue; }
  pc = 0x46320b; continue;
 }
 0x46320b => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x463220; continue; }
  pc = 0x463213; continue;
 }
 0x463213 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x463220); f_00452a5c(cpu);
  pc = 0x463220; continue;
 }
 0x463220 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  cpu.push(0x46322b); f_0044a640(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x463232); f_004529c4(cpu);
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004642cc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4642cc); }
 let mut pc: u32 = 0x4642cc;
 loop { match pc {
 0x4642cc => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xfffffffeu32); }
  if cpu.zf { pc = 0x4642e0; continue; }
  pc = 0x4642d4; continue;
 }
 0x4642d4 => {
  cpu.push(0x4642d9); f_0044c418(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if !cpu.zf { pc = 0x4642f7; continue; }
  pc = 0x4642e0; continue;
 }
 0x4642e0 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  cpu.push(0x4642eb); f_0044a640(cpu);
  pc = 0x4642eb; continue;
 }
 0x4642eb => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4642f7 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x464300); f_0044a4c0(cpu);
  cpu.poll(); pc = 0x4642eb; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
