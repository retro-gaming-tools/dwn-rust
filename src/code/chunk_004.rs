#![allow(warnings)]
use recomp_runtime::Cpu;
use super::*;

pub fn f_0044c994(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44c994); }
 let mut pc: u32 = 0x44c994;
 loop { match pc {
 0x44c994 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x44ca05; continue; }
  pc = 0x44c9a6; continue;
 }
 0x44c9a6 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.ebx)), 0x1u32); }
  if !cpu.zf { pc = 0x44c9f9; continue; }
  pc = 0x44c9b0; continue;
 }
 0x44c9b0 => {
  cpu.push(0x44c9b5); f_00440f70(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0xau32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x44c9ed; continue; }
  pc = 0x44c9c0; continue;
 }
 0x44c9c0 => {
  { let v: u32 = cpu.r32(0x47c868u32.wrapping_add(cpu.edx.wrapping_mul(4))); cpu.edx = v; }
  cpu.poll(); pc = cpu.edx; continue;
 }
 0x44c9ed => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x44c9f9 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x44ca05 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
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
pub fn f_0044c9c9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44c9c9); }
 let mut pc: u32 = 0x44c9c9;
 loop { match pc {
 0x44c9c0 => {
  { let v: u32 = cpu.r32(0x47c868u32.wrapping_add(cpu.edx.wrapping_mul(4))); cpu.edx = v; }
  cpu.poll(); pc = cpu.edx; continue;
 }
 0x44c9c9 => {
  { let v: u32 = cpu.ecx.wrapping_add(0x3u32); cpu.ecx = v; }
  pc = 0x44c9d4; continue;
 }
 0x44c9d4 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0xau32); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x44c9c0; continue; }
  pc = 0x44c9dc; continue;
 }
 0x44c9dc => {
  pc = 0x44c9ed; continue;
 }
 0x44c9ed => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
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
pub fn f_0044c9ce(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44c9ce); }
 let mut pc: u32 = 0x44c9ce;
 loop { match pc {
 0x44c9c0 => {
  { let v: u32 = cpu.r32(0x47c868u32.wrapping_add(cpu.edx.wrapping_mul(4))); cpu.edx = v; }
  cpu.poll(); pc = cpu.edx; continue;
 }
 0x44c9ce => {
  { let v: u32 = cpu.ecx.wrapping_add(0x2u32); cpu.ecx = v; }
  pc = 0x44c9d4; continue;
 }
 0x44c9d4 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0xau32); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x44c9c0; continue; }
  pc = 0x44c9dc; continue;
 }
 0x44c9dc => {
  pc = 0x44c9ed; continue;
 }
 0x44c9ed => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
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
pub fn f_0044c9d3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44c9d3); }
 let mut pc: u32 = 0x44c9d3;
 loop { match pc {
 0x44c9c0 => {
  { let v: u32 = cpu.r32(0x47c868u32.wrapping_add(cpu.edx.wrapping_mul(4))); cpu.edx = v; }
  cpu.poll(); pc = cpu.edx; continue;
 }
 0x44c9d3 => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0xau32); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x44c9c0; continue; }
  pc = 0x44c9dc; continue;
 }
 0x44c9dc => {
  pc = 0x44c9ed; continue;
 }
 0x44c9ed => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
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
pub fn f_0044c9de(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44c9de); }
 let mut pc: u32 = 0x44c9de;
 loop { match pc {
 0x44c9de => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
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
pub fn f_0044ca14(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44ca14); }
 let mut pc: u32 = 0x44ca14;
 loop { match pc {
 0x44ca14 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  cpu.push(0x44ca29); f_00440f70(cpu);
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x44caad; continue; }
  pc = 0x44ca3d; continue;
 }
 0x44ca3d => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x10u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.edx, 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x44ca8c; continue; }
  pc = 0x44ca52; continue;
 }
 0x44ca52 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xau32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x44ca86; continue; }
  pc = 0x44ca5a; continue;
 }
 0x44ca5a => {
  { let v: u32 = cpu.r32(0x47c894u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  cpu.poll(); pc = cpu.eax; continue;
 }
 0x44ca86 => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.edx); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x44ca52; continue; }
  pc = 0x44ca8c; continue;
 }
 0x44ca8c => {
  { cpu.sub32(cpu.ebx, cpu.edx); }
  if cpu.zf { pc = 0x44ca9f; continue; }
  pc = 0x44ca90; continue;
 }
 0x44ca90 => {
  { let v: u32 = 0x47c948u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x44ca9f); f_0043e9ec(cpu);
  pc = 0x44ca9f; continue;
 }
 0x44ca9f => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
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
 0x44caad => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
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
pub fn f_0044ca63(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44ca63); }
 let mut pc: u32 = 0x44ca63;
 loop { match pc {
 0x44ca52 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xau32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x44ca86; continue; }
  pc = 0x44ca5a; continue;
 }
 0x44ca5a => {
  { let v: u32 = cpu.r32(0x47c894u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  cpu.poll(); pc = cpu.eax; continue;
 }
 0x44ca63 => {
  { let v: u32 = cpu.ebx.wrapping_add(0x3u32); cpu.ebx = v; }
  pc = 0x44ca88; continue;
 }
 0x44ca86 => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x44ca88; continue;
 }
 0x44ca88 => {
  { cpu.sub32(cpu.ebx, cpu.edx); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x44ca52; continue; }
  pc = 0x44ca8c; continue;
 }
 0x44ca8c => {
  { cpu.sub32(cpu.ebx, cpu.edx); }
  if cpu.zf { pc = 0x44ca9f; continue; }
  pc = 0x44ca90; continue;
 }
 0x44ca90 => {
  { let v: u32 = 0x47c948u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x44ca9f); f_0043e9ec(cpu);
  pc = 0x44ca9f; continue;
 }
 0x44ca9f => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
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
pub fn f_0044ca68(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44ca68); }
 let mut pc: u32 = 0x44ca68;
 loop { match pc {
 0x44ca52 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xau32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x44ca86; continue; }
  pc = 0x44ca5a; continue;
 }
 0x44ca5a => {
  { let v: u32 = cpu.r32(0x47c894u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  cpu.poll(); pc = cpu.eax; continue;
 }
 0x44ca68 => {
  { let v: u32 = cpu.ebx.wrapping_add(0x2u32); cpu.ebx = v; }
  pc = 0x44ca88; continue;
 }
 0x44ca86 => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x44ca88; continue;
 }
 0x44ca88 => {
  { cpu.sub32(cpu.ebx, cpu.edx); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x44ca52; continue; }
  pc = 0x44ca8c; continue;
 }
 0x44ca8c => {
  { cpu.sub32(cpu.ebx, cpu.edx); }
  if cpu.zf { pc = 0x44ca9f; continue; }
  pc = 0x44ca90; continue;
 }
 0x44ca90 => {
  { let v: u32 = 0x47c948u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x44ca9f); f_0043e9ec(cpu);
  pc = 0x44ca9f; continue;
 }
 0x44ca9f => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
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
pub fn f_0044ca6d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44ca6d); }
 let mut pc: u32 = 0x44ca6d;
 loop { match pc {
 0x44ca52 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xau32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x44ca86; continue; }
  pc = 0x44ca5a; continue;
 }
 0x44ca5a => {
  { let v: u32 = cpu.r32(0x47c894u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  cpu.poll(); pc = cpu.eax; continue;
 }
 0x44ca6d => {
  pc = 0x44ca83; continue;
 }
 0x44ca83 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x44ca88; continue;
 }
 0x44ca86 => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x44ca88; continue;
 }
 0x44ca88 => {
  { cpu.sub32(cpu.ebx, cpu.edx); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x44ca52; continue; }
  pc = 0x44ca8c; continue;
 }
 0x44ca8c => {
  { cpu.sub32(cpu.ebx, cpu.edx); }
  if cpu.zf { pc = 0x44ca9f; continue; }
  pc = 0x44ca90; continue;
 }
 0x44ca90 => {
  { let v: u32 = 0x47c948u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x44ca9f); f_0043e9ec(cpu);
  pc = 0x44ca9f; continue;
 }
 0x44ca9f => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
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
pub fn f_0044ca6f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44ca6f); }
 let mut pc: u32 = 0x44ca6f;
 loop { match pc {
 0x44ca52 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xau32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x44ca86; continue; }
  pc = 0x44ca5a; continue;
 }
 0x44ca5a => {
  { let v: u32 = cpu.r32(0x47c894u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  cpu.poll(); pc = cpu.eax; continue;
 }
 0x44ca6f => {
  { let v: u32 = 0x47c926u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x44ca7e); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x44ca88; continue;
 }
 0x44ca86 => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x44ca88; continue;
 }
 0x44ca88 => {
  { cpu.sub32(cpu.ebx, cpu.edx); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x44ca52; continue; }
  pc = 0x44ca8c; continue;
 }
 0x44ca8c => {
  { cpu.sub32(cpu.ebx, cpu.edx); }
  if cpu.zf { pc = 0x44ca9f; continue; }
  pc = 0x44ca90; continue;
 }
 0x44ca90 => {
  { let v: u32 = 0x47c948u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x44ca9f); f_0043e9ec(cpu);
  pc = 0x44ca9f; continue;
 }
 0x44ca9f => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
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
pub fn f_0044cac0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44cac0); }
 let mut pc: u32 = 0x44cac0;
 loop { match pc {
 0x44cac0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x47c970u32, v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.edx, 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x44cb01; continue; }
  pc = 0x44cad7; continue;
 }
 0x44cad7 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x44cad9; continue;
 }
 0x44cad9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 16u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 16u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x28u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x2cu32); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x44cad9; continue; }
  pc = 0x44cb01; continue;
 }
 0x44cb01 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x44cb0a; continue; }
  pc = 0x44cb08; continue;
 }
 0x44cb08 => {
  let t = cpu.ebx; cpu.push(0x44cb0a); cpu.call(t);
  pc = 0x44cb0a; continue;
 }
 0x44cb0a => {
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
pub fn f_0044cb18(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44cb18); }
 let mut pc: u32 = 0x44cb18;
 loop { match pc {
 0x44cb18 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x47c970u32); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  if !cpu.zf { pc = 0x44cb7b; continue; }
  pc = 0x44cb33; continue;
 }
 0x44cb33 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47c99fu32; cpu.edx = v; }
  { let v = 0x8eu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47c984u32; cpu.push(v); }
  cpu.push(0x44cb4b); f_00442884(cpu);
  { let v: u32 = 0x47c99fu32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x8eu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47c9b3u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x44cb69); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x44cb7b); f_0043e9ec(cpu);
  pc = 0x44cb7b; continue;
 }
 0x44cb7b => {
  { cpu.sub32(cpu.esi, 0x0u32); }
  if (cpu.sf != cpu.of) { pc = 0x44cb8a; continue; }
  pc = 0x44cb80; continue;
 }
 0x44cb80 => {
  { let v: u32 = cpu.r32(0x47c970u32); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0x30u32.wrapping_add(cpu.eax))); }
  if (cpu.sf != cpu.of) { pc = 0x44cbd7; continue; }
  pc = 0x44cb8a; continue;
 }
 0x44cb8a => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47c99fu32; cpu.edx = v; }
  { let v = 0x91u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47c984u32; cpu.push(v); }
  cpu.push(0x44cba2); f_00442884(cpu);
  { let v: u32 = 0x47c99fu32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x91u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47c9b3u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x44cbc0); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x44cbd2); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0x47c970u32); cpu.eax = v; }
  pc = 0x44cbd7; continue;
 }
 0x44cbd7 => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 2u32); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edi, 16u32); cpu.edi = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 2u32); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 16u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.esi); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.ebx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 2u32); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x28u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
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
pub fn f_0044cc10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44cc10); }
 let mut pc: u32 = 0x44cc10;
 loop { match pc {
 0x44cc10 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x47c970u32); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  if !cpu.zf { pc = 0x44cc73; continue; }
  pc = 0x44cc2b; continue;
 }
 0x44cc2b => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47c99fu32; cpu.edx = v; }
  { let v = 0xafu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47c984u32; cpu.push(v); }
  cpu.push(0x44cc43); f_00442884(cpu);
  { let v: u32 = 0x47c99fu32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0xafu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47c9b3u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x44cc61); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x44cc73); f_0043e9ec(cpu);
  pc = 0x44cc73; continue;
 }
 0x44cc73 => {
  { cpu.sub32(cpu.esi, 0x0u32); }
  if (cpu.sf != cpu.of) { pc = 0x44cc82; continue; }
  pc = 0x44cc78; continue;
 }
 0x44cc78 => {
  { let v: u32 = cpu.r32(0x47c970u32); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0x30u32.wrapping_add(cpu.eax))); }
  if (cpu.sf != cpu.of) { pc = 0x44cccf; continue; }
  pc = 0x44cc82; continue;
 }
 0x44cc82 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47c99fu32; cpu.edx = v; }
  { let v = 0xb2u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47c984u32; cpu.push(v); }
  cpu.push(0x44cc9a); f_00442884(cpu);
  { let v: u32 = 0x47c99fu32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0xb2u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47c9b3u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x44ccb8); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x44ccca); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0x47c970u32); cpu.eax = v; }
  pc = 0x44cccf; continue;
 }
 0x44cccf => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 2u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 2u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 2u32); cpu.edx = v; }
  { let v: u32 = cpu.r16(0xau32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1))) as i16 as i32 as u32; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r16(0xeu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1))) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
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
pub fn f_0044cd00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44cd00); }
 let mut pc: u32 = 0x44cd00;
 loop { match pc {
 0x44cd00 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x47c970u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x44cd59; continue; }
  pc = 0x44cd11; continue;
 }
 0x44cd11 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47c99fu32; cpu.edx = v; }
  { let v = 0xcau32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47c984u32; cpu.push(v); }
  cpu.push(0x44cd29); f_00442884(cpu);
  { let v: u32 = 0x47c99fu32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0xcau32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47c9b3u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x44cd47); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x44cd59); f_0043e9ec(cpu);
  pc = 0x44cd59; continue;
 }
 0x44cd59 => {
  { cpu.sub32(cpu.ebx, 0x0u32); }
  if (cpu.sf != cpu.of) { pc = 0x44cd69; continue; }
  pc = 0x44cd5e; continue;
 }
 0x44cd5e => {
  { let v: u32 = cpu.r32(0x47c970u32); cpu.edx = v; }
  { cpu.sub32(cpu.ebx, cpu.r32(0x30u32.wrapping_add(cpu.edx))); }
  if (cpu.sf != cpu.of) { pc = 0x44cdb7; continue; }
  pc = 0x44cd69; continue;
 }
 0x44cd69 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47c99fu32; cpu.edx = v; }
  { let v = 0xcdu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47c984u32; cpu.push(v); }
  cpu.push(0x44cd81); f_00442884(cpu);
  { let v: u32 = 0x47c99fu32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0xcdu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47c9b3u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x44cd9f); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x44cdb1); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0x47c970u32); cpu.edx = v; }
  pc = 0x44cdb7; continue;
 }
 0x44cdb7 => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.r16(0xau32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1))) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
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
pub fn f_0044cdd8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44cdd8); }
 let mut pc: u32 = 0x44cdd8;
 loop { match pc {
 0x44cdd8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x47c970u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x44ce31; continue; }
  pc = 0x44cde9; continue;
 }
 0x44cde9 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47c99fu32; cpu.edx = v; }
  { let v = 0xe4u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47c984u32; cpu.push(v); }
  cpu.push(0x44ce01); f_00442884(cpu);
  { let v: u32 = 0x47c99fu32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0xe4u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47c9b3u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x44ce1f); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x44ce31); f_0043e9ec(cpu);
  pc = 0x44ce31; continue;
 }
 0x44ce31 => {
  { cpu.sub32(cpu.ebx, 0x0u32); }
  if (cpu.sf != cpu.of) { pc = 0x44ce41; continue; }
  pc = 0x44ce36; continue;
 }
 0x44ce36 => {
  { let v: u32 = cpu.r32(0x47c970u32); cpu.edx = v; }
  { cpu.sub32(cpu.ebx, cpu.r32(0x30u32.wrapping_add(cpu.edx))); }
  if (cpu.sf != cpu.of) { pc = 0x44ce8f; continue; }
  pc = 0x44ce41; continue;
 }
 0x44ce41 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47c99fu32; cpu.edx = v; }
  { let v = 0xe7u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47c984u32; cpu.push(v); }
  cpu.push(0x44ce59); f_00442884(cpu);
  { let v: u32 = 0x47c99fu32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0xe7u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47c9b3u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x44ce77); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x44ce89); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0x47c970u32); cpu.edx = v; }
  pc = 0x44ce8f; continue;
 }
 0x44ce8f => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.r16(0xeu32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1))) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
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
pub fn f_0044ceb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44ceb0); }
 let mut pc: u32 = 0x44ceb0;
 loop { match pc {
 0x44ceb0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x47c970u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x44cf09; continue; }
  pc = 0x44cec1; continue;
 }
 0x44cec1 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47c99fu32; cpu.edx = v; }
  { let v = 0xfeu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47c984u32; cpu.push(v); }
  cpu.push(0x44ced9); f_00442884(cpu);
  { let v: u32 = 0x47c99fu32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0xfeu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47c9b3u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x44cef7); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x44cf09); f_0043e9ec(cpu);
  pc = 0x44cf09; continue;
 }
 0x44cf09 => {
  { cpu.sub32(cpu.ebx, 0x0u32); }
  if (cpu.sf != cpu.of) { pc = 0x44cf19; continue; }
  pc = 0x44cf0e; continue;
 }
 0x44cf0e => {
  { let v: u32 = cpu.r32(0x47c970u32); cpu.edx = v; }
  { cpu.sub32(cpu.ebx, cpu.r32(0x30u32.wrapping_add(cpu.edx))); }
  if (cpu.sf != cpu.of) { pc = 0x44cf67; continue; }
  pc = 0x44cf19; continue;
 }
 0x44cf19 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47c99fu32; cpu.edx = v; }
  { let v = 0x101u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47c984u32; cpu.push(v); }
  cpu.push(0x44cf31); f_00442884(cpu);
  { let v: u32 = 0x47c99fu32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x101u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47c9b3u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x44cf4f); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x44cf61); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0x47c970u32); cpu.edx = v; }
  pc = 0x44cf67; continue;
 }
 0x44cf67 => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.r16(0xau32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1))) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x140u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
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
pub fn f_0044cf90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44cf90); }
 let mut pc: u32 = 0x44cf90;
 loop { match pc {
 0x44cf90 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x47c970u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x44cfe9; continue; }
  pc = 0x44cfa1; continue;
 }
 0x44cfa1 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47c99fu32; cpu.edx = v; }
  { let v = 0x118u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47c984u32; cpu.push(v); }
  cpu.push(0x44cfb9); f_00442884(cpu);
  { let v: u32 = 0x47c99fu32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x118u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47c9b3u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x44cfd7); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x44cfe9); f_0043e9ec(cpu);
  pc = 0x44cfe9; continue;
 }
 0x44cfe9 => {
  { cpu.sub32(cpu.ebx, 0x0u32); }
  if (cpu.sf != cpu.of) { pc = 0x44cff9; continue; }
  pc = 0x44cfee; continue;
 }
 0x44cfee => {
  { let v: u32 = cpu.r32(0x47c970u32); cpu.edx = v; }
  { cpu.sub32(cpu.ebx, cpu.r32(0x30u32.wrapping_add(cpu.edx))); }
  if (cpu.sf != cpu.of) { pc = 0x44d047; continue; }
  pc = 0x44cff9; continue;
 }
 0x44cff9 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47c99fu32; cpu.edx = v; }
  { let v = 0x11bu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47c984u32; cpu.push(v); }
  cpu.push(0x44d011); f_00442884(cpu);
  { let v: u32 = 0x47c99fu32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x11bu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47c9b3u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x44d02f); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x44d041); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0x47c970u32); cpu.edx = v; }
  pc = 0x44d047; continue;
 }
 0x44d047 => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.ebx); cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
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
pub fn f_0044d064(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44d064); }
 let mut pc: u32 = 0x44d064;
 loop { match pc {
 0x44d064 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x47c970u32); cpu.ebx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.sub32(cpu.edi, 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x44d092; continue; }
  pc = 0x44d080; continue;
 }
 0x44d080 => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  pc = 0x44d082; continue;
 }
 0x44d082 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.edx); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.esi); }
  if cpu.zf { pc = 0x44d0af; continue; }
  pc = 0x44d089; continue;
 }
 0x44d089 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x2cu32); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x30u32.wrapping_add(cpu.ebx))); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x44d082; continue; }
  pc = 0x44d092; continue;
 }
 0x44d092 => {
  { let v: u32 = 0x47c9cau32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x44d0a1); f_0043e9ec(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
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
 0x44d0af => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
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
pub fn f_0044d0c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44d0c0); }
 let mut pc: u32 = 0x44d0c0;
 loop { match pc {
 0x44d0c0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x47c970u32); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x30u32.wrapping_add(cpu.ecx)), 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x44d1ba; continue; }
  pc = 0x44d0dc; continue;
 }
 0x44d0dc => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.ecx)); cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 2u32); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.edi); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 2u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5be74cu32); cpu.esi = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.edi); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = cpu.r8(0xeu32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(1))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0xfu32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(1))); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u8 = cpu.r8(0xau32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(1))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0xbu32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(1))); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x44d172; continue; }
  pc = 0x44d123; continue;
 }
 0x44d123 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(1))); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(1))); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(1))); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.r32(0x14u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(1)))); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r16(0xau32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(1))) as i16 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r16(0xeu32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(1))) as i16 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0xau32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(1))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0xbu32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(1))); cpu.edx = (cpu.edx & 0xffff00ff) | ((v as u32) << 8); }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if !cpu.zf { pc = 0x44d169; continue; }
  pc = 0x44d15b; continue;
 }
 0x44d15b => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u16 = cpu.r16(0xeu32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(1))); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if cpu.zf { pc = 0x44d172; continue; }
  pc = 0x44d169; continue;
 }
 0x44d169 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(1)), v); }
  pc = 0x44d172; continue;
 }
 0x44d172 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x44d180); f_00454d88(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x5be74cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(1))); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x18u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  cpu.push(0x44d1a4); f_0044ddf8(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x47c970u32); cpu.ecx = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x30u32.wrapping_add(cpu.ecx))); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x44d0dc; continue; }
  pc = 0x44d1ba; continue;
 }
 0x44d1ba => {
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
pub fn f_0044d1c8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44d1c8); }
 let mut pc: u32 = 0x44d1c8;
 loop { match pc {
 0x44d1c8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x30u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x47c970u32); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x30u32.wrapping_add(cpu.eax)), 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x44d441; continue; }
  pc = 0x44d1e3; continue;
 }
 0x44d1e3 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x44d1e5; continue;
 }
 0x44d1e5 => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ebx); cpu.edx = v; }
  { let v: u32 = cpu.r16(0xau32.wrapping_add(cpu.ebx).wrapping_add(cpu.ecx.wrapping_mul(1))) as i16 as i32 as u32; cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r16(0xeu32.wrapping_add(cpu.ebx).wrapping_add(cpu.ecx.wrapping_mul(1))) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ecx.wrapping_mul(1))); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x44d434; continue; }
  pc = 0x44d20b; continue;
 }
 0x44d20b => {
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x44d211; continue;
 }
 0x44d211 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, 0x400u32); }
  if !cpu.zf { pc = 0x44d26d; continue; }
  pc = 0x44d220; continue;
 }
 0x44d220 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  cpu.push(0x44d227); f_0044dc20(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x44d41f; continue; }
  pc = 0x44d231; continue;
 }
 0x44d231 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi.wrapping_add(0x18u32); cpu.esi = v; }
  pc = 0x44d23a; continue;
 }
 0x44d23a => {
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x44d246); f_0044dcc0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x44d258; continue; }
  pc = 0x44d24a; continue;
 }
 0x44d24a => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x44d258); f_0044dfb0(cpu);
  pc = 0x44d258; continue;
 }
 0x44d258 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x44d25f); f_0044dc20(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { cpu.poll(); pc = 0x44d23a; continue; }
  pc = 0x44d265; continue;
 }
 0x44d265 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x44d41f; continue;
 }
 0x44d26d => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  cpu.push(0x44d274); f_00449860(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5be73cu32, v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5be740u32, v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5be744u32, v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5be748u32, v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5be72cu32, v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5be730u32, v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5be734u32, v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x5be738u32, v); }
  { let v: u32 = cpu.r32(0x5be73cu32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x44d2f5; continue; }
  pc = 0x44d2bf; continue;
 }
 0x44d2bf => {
  { let v: u32 = cpu.r32(0x5be744u32); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x44d2e7; continue; }
  pc = 0x44d2c9; continue;
 }
 0x44d2c9 => {
  { let v: u32 = cpu.r32(0x5be740u32); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x44d2df; continue; }
  pc = 0x44d2d3; continue;
 }
 0x44d2d3 => {
  { let v: u32 = cpu.r32(0x5be748u32); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x44d311; continue; }
  pc = 0x44d2dd; continue;
 }
 0x44d2dd => {
  pc = 0x44d307; continue;
 }
 0x44d2df => {
  { let v: u32 = cpu.r32(0x5be748u32); cpu.ecx = v; }
  pc = 0x44d307; continue;
 }
 0x44d2e7 => {
  { let v: u32 = cpu.r32(0x5be740u32); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x5be748u32); cpu.ecx = v; }
  pc = 0x44d307; continue;
 }
 0x44d2f5 => {
  { let v: u32 = cpu.r32(0x5be744u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5be740u32); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x5be748u32); cpu.ecx = v; }
  pc = 0x44d307; continue;
 }
 0x44d307 => {
  { let v: u32 = 0x1u32; cpu.w32(0x5be728u32, v); }
  pc = 0x44d311; continue;
 }
 0x44d311 => {
  { cpu.sub32(cpu.eax, 0x0u32); }
  if (cpu.sf != cpu.of) { pc = 0x44d32a; continue; }
  pc = 0x44d316; continue;
 }
 0x44d316 => {
  { cpu.sub32(cpu.eax, 0x280u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x44d334; continue; }
  pc = 0x44d31e; continue;
 }
 0x44d31e => {
  { let v: u32 = 0x280u32; cpu.w32(0x5be73cu32, v); }
  pc = 0x44d334; continue;
 }
 0x44d32a => {
  { let v: u32 = 0x0u32; cpu.w32(0x5be73cu32, v); }
  pc = 0x44d334; continue;
 }
 0x44d334 => {
  { cpu.sub32(cpu.edx, 0x280u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x44d34d; continue; }
  pc = 0x44d33c; continue;
 }
 0x44d33c => {
  { cpu.sub32(cpu.edx, 0x0u32); }
  if (cpu.sf == cpu.of) { pc = 0x44d357; continue; }
  pc = 0x44d341; continue;
 }
 0x44d341 => {
  { let v: u32 = 0x0u32; cpu.w32(0x5be744u32, v); }
  pc = 0x44d357; continue;
 }
 0x44d34d => {
  { let v: u32 = 0x280u32; cpu.w32(0x5be744u32, v); }
  pc = 0x44d357; continue;
 }
 0x44d357 => {
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x5be740u32, v); }
  if (cpu.sf != cpu.of) { pc = 0x44d378; continue; }
  pc = 0x44d360; continue;
 }
 0x44d360 => {
  { cpu.sub32(cpu.r32(0x5be740u32), 0x1b0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x44d382; continue; }
  pc = 0x44d36c; continue;
 }
 0x44d36c => {
  { let v: u32 = 0x1b0u32; cpu.w32(0x5be740u32, v); }
  pc = 0x44d382; continue;
 }
 0x44d378 => {
  { let v: u32 = 0x0u32; cpu.w32(0x5be740u32, v); }
  pc = 0x44d382; continue;
 }
 0x44d382 => {
  { cpu.sub32(cpu.ecx, 0x1b0u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x44d39b; continue; }
  pc = 0x44d38a; continue;
 }
 0x44d38a => {
  { cpu.sub32(cpu.ecx, 0x0u32); }
  if (cpu.sf == cpu.of) { pc = 0x44d3a5; continue; }
  pc = 0x44d38f; continue;
 }
 0x44d38f => {
  { let v: u32 = 0x0u32; cpu.w32(0x5be748u32, v); }
  pc = 0x44d3a5; continue;
 }
 0x44d39b => {
  { let v: u32 = 0x1b0u32; cpu.w32(0x5be748u32, v); }
  pc = 0x44d3a5; continue;
 }
 0x44d3a5 => {
  { let v: u32 = cpu.r32(0x5be73cu32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x5be740u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x5be744u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x5be748u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x5be744u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5be73cu32); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if cpu.zf { pc = 0x44d3f2; continue; }
  pc = 0x44d3d4; continue;
 }
 0x44d3d4 => {
  { let v: u32 = cpu.r32(0x5be748u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5be740u32); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if cpu.zf { pc = 0x44d3f2; continue; }
  pc = 0x44d3e3; continue;
 }
 0x44d3e3 => {
  { let v: u32 = 0x5be73cu32; cpu.eax = v; }
  cpu.push(0x44d3ed); f_0044db30(cpu);
  cpu.push(0x44d3f2); f_0044df1c(cpu);
  pc = 0x44d3f2; continue;
 }
 0x44d3f2 => {
  { let v: u32 = cpu.r32(0x5be734u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5be72cu32); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if cpu.zf { pc = 0x44d41f; continue; }
  pc = 0x44d401; continue;
 }
 0x44d401 => {
  { let v: u32 = cpu.r32(0x5be738u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5be730u32); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if cpu.zf { pc = 0x44d41f; continue; }
  pc = 0x44d410; continue;
 }
 0x44d410 => {
  { let v: u32 = 0x5be72cu32; cpu.eax = v; }
  cpu.push(0x44d41a); f_0044db30(cpu);
  cpu.push(0x44d41f); f_0044df1c(cpu);
  pc = 0x44d41f; continue;
 }
 0x44d41f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { cpu.poll(); pc = 0x44d211; continue; }
  pc = 0x44d429; continue;
 }
 0x44d429 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x47c970u32); cpu.eax = v; }
  pc = 0x44d434; continue;
 }
 0x44d434 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x2cu32); cpu.ebx = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0x30u32.wrapping_add(cpu.eax))); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x44d1e5; continue; }
  pc = 0x44d441; continue;
 }
 0x44d441 => {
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
pub fn f_0044d450(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44d450); }
 let mut pc: u32 = 0x44d450;
 loop { match pc {
 0x44d450 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x44d45a); f_00447370(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x44d4a8; continue; }
  pc = 0x44d45e; continue;
 }
 0x44d45e => {
  { cpu.sub32(cpu.r32(0x5be724u32), 0x1u32); }
  if cpu.zf { pc = 0x44d48a; continue; }
  pc = 0x44d467; continue;
 }
 0x44d467 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  cpu.push(0x44d46e); f_0044dc20(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x44d4a3; continue; }
  pc = 0x44d474; continue;
 }
 0x44d474 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x44d47b); f_0044750c(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x44d482); f_0044dc20(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { cpu.poll(); pc = 0x44d474; continue; }
  pc = 0x44d488; continue;
 }
 0x44d488 => {
  pc = 0x44d4a3; continue;
 }
 0x44d48a => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5be724u32, v); }
  cpu.push(0x44d499); f_00447790(cpu);
  { let v: u32 = 0x47c974u32; cpu.eax = v; }
  cpu.push(0x44d4a3); f_0044750c(cpu);
  pc = 0x44d4a3; continue;
 }
 0x44d4a3 => {
  cpu.push(0x44d4a8); f_00447524(cpu);
  pc = 0x44d4a8; continue;
 }
 0x44d4a8 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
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
pub fn f_0044d4b4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44d4b4); }
 let mut pc: u32 = 0x44d4b4;
 loop { match pc {
 0x44d4b4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x47c970u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x44d69c; continue; }
  pc = 0x44d4c6; continue;
 }
 0x44d4c6 => {
  { let v: u32 = cpu.r32(0x5be744u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5be73cu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if cpu.zf { pc = 0x44d579; continue; }
  pc = 0x44d4d9; continue;
 }
 0x44d4d9 => {
  { let v: u32 = cpu.r32(0x5be748u32); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x5be740u32); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x44d579; continue; }
  pc = 0x44d4ed; continue;
 }
 0x44d4ed => {
  { let v: u32 = cpu.ebx.wrapping_add(0x14u32); cpu.ebx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xffffffd8u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x5be740u32, v); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x5be748u32, v); }
  { let v: u32 = cpu.add32(cpu.ecx, 0x80000000u32); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.ecx, 0x80000000u32); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5be73cu32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x5be744u32, v); }
  { cpu.sub32(cpu.eax, 0x0u32); }
  if (cpu.sf == cpu.of) { pc = 0x44d530; continue; }
  pc = 0x44d526; continue;
 }
 0x44d526 => {
  { let v: u32 = 0x0u32; cpu.w32(0x5be73cu32, v); }
  pc = 0x44d530; continue;
 }
 0x44d530 => {
  { cpu.sub32(cpu.r32(0x5be744u32), 0x280u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x44d546; continue; }
  pc = 0x44d53c; continue;
 }
 0x44d53c => {
  { let v: u32 = 0x280u32; cpu.w32(0x5be744u32, v); }
  pc = 0x44d546; continue;
 }
 0x44d546 => {
  { cpu.sub32(cpu.r32(0x5be740u32), 0x0u32); }
  if (cpu.sf == cpu.of) { pc = 0x44d559; continue; }
  pc = 0x44d54f; continue;
 }
 0x44d54f => {
  { let v: u32 = 0x0u32; cpu.w32(0x5be740u32, v); }
  pc = 0x44d559; continue;
 }
 0x44d559 => {
  { cpu.sub32(cpu.r32(0x5be748u32), 0x1b0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x44d56f; continue; }
  pc = 0x44d565; continue;
 }
 0x44d565 => {
  { let v: u32 = 0x1b0u32; cpu.w32(0x5be748u32, v); }
  pc = 0x44d56f; continue;
 }
 0x44d56f => {
  { let v: u32 = 0x5be73cu32; cpu.eax = v; }
  cpu.push(0x44d579); f_0044db30(cpu);
  pc = 0x44d579; continue;
 }
 0x44d579 => {
  { let v: u32 = cpu.r32(0x5be734u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5be72cu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if cpu.zf { pc = 0x44d62c; continue; }
  pc = 0x44d58c; continue;
 }
 0x44d58c => {
  { let v: u32 = cpu.r32(0x5be738u32); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x5be730u32); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x44d62c; continue; }
  pc = 0x44d5a0; continue;
 }
 0x44d5a0 => {
  { let v: u32 = cpu.ebx.wrapping_add(0x14u32); cpu.ebx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xffffffd8u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x5be730u32, v); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x5be738u32, v); }
  { let v: u32 = cpu.add32(cpu.ecx, 0x80000000u32); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.ecx, 0x80000000u32); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5be72cu32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x5be734u32, v); }
  { cpu.sub32(cpu.eax, 0x0u32); }
  if (cpu.sf == cpu.of) { pc = 0x44d5e3; continue; }
  pc = 0x44d5d9; continue;
 }
 0x44d5d9 => {
  { let v: u32 = 0x0u32; cpu.w32(0x5be72cu32, v); }
  pc = 0x44d5e3; continue;
 }
 0x44d5e3 => {
  { cpu.sub32(cpu.r32(0x5be734u32), 0x280u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x44d5f9; continue; }
  pc = 0x44d5ef; continue;
 }
 0x44d5ef => {
  { let v: u32 = 0x280u32; cpu.w32(0x5be734u32, v); }
  pc = 0x44d5f9; continue;
 }
 0x44d5f9 => {
  { cpu.sub32(cpu.r32(0x5be730u32), 0x0u32); }
  if (cpu.sf == cpu.of) { pc = 0x44d60c; continue; }
  pc = 0x44d602; continue;
 }
 0x44d602 => {
  { let v: u32 = 0x0u32; cpu.w32(0x5be730u32, v); }
  pc = 0x44d60c; continue;
 }
 0x44d60c => {
  { cpu.sub32(cpu.r32(0x5be738u32), 0x1b0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x44d622; continue; }
  pc = 0x44d618; continue;
 }
 0x44d618 => {
  { let v: u32 = 0x1b0u32; cpu.w32(0x5be738u32, v); }
  pc = 0x44d622; continue;
 }
 0x44d622 => {
  { let v: u32 = 0x5be72cu32; cpu.eax = v; }
  cpu.push(0x44d62c); f_0044db30(cpu);
  pc = 0x44d62c; continue;
 }
 0x44d62c => {
  cpu.push(0x44d631); f_0044d0c0(cpu);
  cpu.push(0x44d636); f_0044df1c(cpu);
  { let v: u32 = cpu.r32(0x5bdd64u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x44d64b; continue; }
  pc = 0x44d63f; continue;
 }
 0x44d63f => {
  cpu.push(0x44d644); f_0044d1c8(cpu);
  cpu.push(0x44d649); f_0044d450(cpu);
  pc = 0x44d668; continue;
 }
 0x44d64b => {
  cpu.push(0x44d650); f_00447370(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x44d668; continue; }
  pc = 0x44d654; continue;
 }
 0x44d654 => {
  cpu.push(0x44d659); f_00447490(cpu);
  cpu.push(0x44d65e); f_0044d1c8(cpu);
  cpu.push(0x44d663); f_004474e0(cpu);
  cpu.push(0x44d668); f_00447524(cpu);
  pc = 0x44d668; continue;
 }
 0x44d668 => {
  { let v: u32 = cpu.r32(0x5be728u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x44d67d; continue; }
  pc = 0x44d671; continue;
 }
 0x44d671 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5be728u32, v); }
  cpu.push(0x44d67d); f_0040741c(cpu);
  pc = 0x44d67d; continue;
 }
 0x44d67d => {
  cpu.push(0x44d682); f_004478d4(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x44d68d; continue; }
  pc = 0x44d686; continue;
 }
 0x44d686 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  cpu.push(0x44d68d); f_0044d6a8(cpu);
  pc = 0x44d68d; continue;
 }
 0x44d68d => {
  cpu.push(0x44d692); f_0044db10(cpu);
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x44d69c => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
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
pub fn f_0044d6a8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44d6a8); }
 let mut pc: u32 = 0x44d6a8;
 loop { match pc {
 0x44d6a8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x44d6c0; continue; }
  pc = 0x44d6b1; continue;
 }
 0x44d6b1 => {
  cpu.push(0x44d6b6); f_00423d2a(cpu);
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.push(0x44d6c0); f_00447790(cpu);
  pc = 0x44d6c0; continue;
 }
 0x44d6c0 => {
  { let v: u32 = cpu.r32(0x5bdd64u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x44d6fe; continue; }
  pc = 0x44d6c9; continue;
 }
 0x44d6c9 => {
  { let v: u32 = cpu.r32(0x47c970u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x44d6f3; continue; }
  pc = 0x44d6d2; continue;
 }
 0x44d6d2 => {
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if (cpu.sf != cpu.of) { pc = 0x44d6f3; continue; }
  pc = 0x44d6d8; continue;
 }
 0x44d6d8 => {
  { let v: u32 = 0x1u32; cpu.esi = v; }
  pc = 0x44d6dd; continue;
 }
 0x44d6dd => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x47c970u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x28u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  if (cpu.sf == cpu.of) { cpu.poll(); pc = 0x44d6dd; continue; }
  pc = 0x44d6f3; continue;
 }
 0x44d6f3 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x44d6fe => {
  { let v: u32 = 0x1u32; cpu.w32(0x5be724u32, v); }
  cpu.poll(); pc = 0x44d6f3; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0044d70c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44d70c); }
 let mut pc: u32 = 0x44d70c;
 loop { match pc {
 0x44d70c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x1fu32; cpu.eax = v; }
  cpu.push(0x44d71e); f_0044ab74(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x44d7b1; continue; }
  pc = 0x44d726; continue;
 }
 0x44d726 => {
  { let v: u32 = 0x1fu32; cpu.eax = v; }
  cpu.push(0x44d730); f_0044ab74(cpu);
  cpu.push(0x44d735); f_00440f70(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  cpu.push(0x44d73d); f_00440f70(cpu);
  cpu.push(0x44d742); f_00453ff0(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  cpu.push(0x44d749); f_00447370(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x44d79d; continue; }
  pc = 0x44d751; continue;
 }
 0x44d751 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x44d760); f_00454720(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x44d76a); f_00454854(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x44d774); f_004547b8(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x44d77e); f_004548ec(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x44d786); f_00447490(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x44d793); f_0044dfb0(cpu);
  cpu.push(0x44d798); f_004474e0(cpu);
  cpu.push(0x44d79d); f_00447524(cpu);
  pc = 0x44d79d; continue;
 }
 0x44d79d => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5be720u32, v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x44d7b1 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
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
pub fn f_0044d7c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44d7c0); }
 let mut pc: u32 = 0x44d7c0;
 loop { match pc {
 0x44d7c0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5be84cu32, v); }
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
pub fn f_0044d7d4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44d7d4); }
 let mut pc: u32 = 0x44d7d4;
 loop { match pc {
 0x44d7d4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5be824u32, v); }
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
pub fn f_0044d7e8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44d7e8); }
 let mut pc: u32 = 0x44d7e8;
 loop { match pc {
 0x44d7e8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x5be820u32); cpu.eax = v; }
  cpu.push(0x44d7fc); f_00440f70(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.edi)), 0xau32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x44d9dc; continue; }
  pc = 0x44d808; continue;
 }
 0x44d808 => {
  { let v: u32 = cpu.r32(0x5be824u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x44d8c9; continue; }
  pc = 0x44d815; continue;
 }
 0x44d815 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5be81cu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if cpu.zf { pc = 0x44d86e; continue; }
  pc = 0x44d821; continue;
 }
 0x44d821 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47ca6au32; cpu.edx = v; }
  { let v = 0xbdu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47ca4fu32; cpu.push(v); }
  cpu.push(0x44d839); f_00442884(cpu);
  { let v: u32 = 0x47ca6au32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0xbdu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47ca79u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x44d857); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x44d869); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0x5be81cu32); cpu.eax = v; }
  pc = 0x44d86e; continue;
 }
 0x44d86e => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.eax, 0x0u32); }
  if (cpu.cf || cpu.zf) { pc = 0x44d8b3; continue; }
  pc = 0x44d875; continue;
 }
 0x44d875 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x44d877; continue;
 }
 0x44d877 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x5be750u32); cpu.eax = v; }
  { let v: u32 = 0x5be754u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5be824u32.wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi).wrapping_add(cpu.ebx.wrapping_mul(8))); cpu.ecx = v; }
  cpu.push(0x44d89f); f_0044c73c(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  cpu.push(0x44d8a7); f_0044c790(cpu);
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x14u32); cpu.esi = v; }
  { cpu.sub32(cpu.ebx, cpu.r32(0x5be81cu32)); }
  if cpu.cf { cpu.poll(); pc = 0x44d877; continue; }
  pc = 0x44d8b3; continue;
 }
 0x44d8b3 => {
  cpu.push(0x44d8b8); f_0045c584(cpu);
  cpu.push(0x44d8bd); f_0045c3cc(cpu);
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
 0x44d8c9 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5be81cu32, v); }
  { cpu.sub32(cpu.eax, 0x0u32); }
  if (cpu.cf || cpu.zf) { pc = 0x44d977; continue; }
  pc = 0x44d8dc; continue;
 }
 0x44d8dc => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x44d8de; continue;
 }
 0x44d8de => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi).wrapping_add(cpu.ebx.wrapping_mul(8))); cpu.eax = v; }
  cpu.push(0x44d8e7); f_00440f70(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x44d8ef); f_00453ff0(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x5be824u32.wrapping_add(cpu.ebx.wrapping_mul(4)), v); }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  cpu.push(0x44d900); f_0044cf90(cpu);
  { let v: u32 = cpu.r32(0x5be824u32.wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.edx = v; }
  cpu.push(0x44d90c); f_00454080(cpu);
  { let v: u32 = cpu.r32(0x5be824u32.wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  cpu.push(0x44d91a); f_004545b0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x5be750u32); cpu.eax = v; }
  { let v: u32 = 0x5be754u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5be824u32.wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi).wrapping_add(cpu.ebx.wrapping_mul(8))); cpu.ecx = v; }
  cpu.push(0x44d93f); f_0044c73c(cpu);
  { cpu.sub32(cpu.ebx, 0x0u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x44d956; continue; }
  pc = 0x44d944; continue;
 }
 0x44d944 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x5be754u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  cpu.push(0x44d954); f_0044bca8(cpu);
  pc = 0x44d967; continue;
 }
 0x44d956 => {
  { let v: u32 = cpu.r32(0x5be820u32.wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5be824u32.wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x44d967; continue;
 }
 0x44d967 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x14u32); cpu.esi = v; }
  { cpu.sub32(cpu.ebx, cpu.r32(0x5be81cu32)); }
  if cpu.cf { cpu.poll(); pc = 0x44d8de; continue; }
  pc = 0x44d977; continue;
 }
 0x44d977 => {
  { cpu.sub32(cpu.r32(0x5be84cu32), 0x1u32); }
  if !cpu.zf { pc = 0x44d991; continue; }
  pc = 0x44d980; continue;
 }
 0x44d980 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  cpu.push(0x44d987); f_0044fa14(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x5be84cu32, v); }
  pc = 0x44d991; continue;
 }
 0x44d991 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x5be81cu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x0u32); }
  if (cpu.cf || cpu.zf) { pc = 0x44d9ba; continue; }
  pc = 0x44d99d; continue;
 }
 0x44d99d => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x44d99f; continue;
 }
 0x44d99f => {
  { let v: u32 = 0x5be754u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  cpu.push(0x44d9aa); f_0044c790(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x44d9cb; continue; }
  pc = 0x44d9ae; continue;
 }
 0x44d9ae => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x14u32); cpu.ebx = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0x5be81cu32)); }
  if cpu.cf { cpu.poll(); pc = 0x44d99f; continue; }
  pc = 0x44d9ba; continue;
 }
 0x44d9ba => {
  cpu.push(0x44d9bf); f_0045c584(cpu);
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x44d9c9); f_0045c598(cpu);
  cpu.poll(); pc = 0x44d991; continue;
 }
 0x44d9cb => {
  { let v: u32 = 0x47ca2cu32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x44d9da); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x44d9ae; continue;
 }
 0x44d9dc => {
  { let v: u32 = 0x47ca00u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x44d9eb); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x44d808; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0044d9f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44d9f0); }
 let mut pc: u32 = 0x44d9f0;
 loop { match pc {
 0x44d9f0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5be820u32, v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x44da02); f_00440f70(cpu);
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = 0x18u32; cpu.eax = v; }
  { let v = cpu.ecx; cpu.div32(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x5be750u32, v); }
  { let v: u32 = 0x80e0u32; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x44d7e8u32; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x44da2f); f_0045c310(cpu);
  { let v: u32 = cpu.r32(0x5be824u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x44da3d; continue; }
  pc = 0x44da38; continue;
 }
 0x44da38 => {
  cpu.push(0x44da3d); f_0044e190(cpu);
  pc = 0x44da3d; continue;
 }
 0x44da3d => {
  cpu.push(0x44da42); f_0045c584(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x44da50; continue; }
  pc = 0x44da46; continue;
 }
 0x44da46 => {
  cpu.push(0x44da4b); f_0045c584(cpu);
  cpu.push(0x44da50); f_0045c664(cpu);
  pc = 0x44da50; continue;
 }
 0x44da50 => {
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
pub fn f_0044da5c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44da5c); }
 let mut pc: u32 = 0x44da5c;
 loop { match pc {
 0x44da5c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x5be824u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x44da80; continue; }
  pc = 0x44da68; continue;
 }
 0x44da68 => {
  cpu.push(0x44da6d); f_0045c584(cpu);
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x44da77); f_0045c598(cpu);
  { let v: u32 = cpu.r32(0x5be824u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { cpu.poll(); pc = 0x44da68; continue; }
  pc = 0x44da80; continue;
 }
 0x44da80 => {
  cpu.push(0x44da85); f_004547b8(cpu);
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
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
pub fn f_0044da90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44da90); }
 let mut pc: u32 = 0x44da90;
 loop { match pc {
 0x44da90 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x5be824u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x44dab4; continue; }
  pc = 0x44da9c; continue;
 }
 0x44da9c => {
  cpu.push(0x44daa1); f_0045c584(cpu);
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x44daab); f_0045c598(cpu);
  { let v: u32 = cpu.r32(0x5be824u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { cpu.poll(); pc = 0x44da9c; continue; }
  pc = 0x44dab4; continue;
 }
 0x44dab4 => {
  cpu.push(0x44dab9); f_004548ec(cpu);
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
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
pub fn f_0044dac4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44dac4); }
 let mut pc: u32 = 0x44dac4;
 loop { match pc {
 0x44dac4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x5be820u32); cpu.eax = v; }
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
pub fn f_0044dad8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44dad8); }
 let mut pc: u32 = 0x44dad8;
 loop { match pc {
 0x44dad8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x5be824u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x44dafc; continue; }
  pc = 0x44dae4; continue;
 }
 0x44dae4 => {
  cpu.push(0x44dae9); f_0045c584(cpu);
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x44daf3); f_0045c598(cpu);
  { let v: u32 = cpu.r32(0x5be824u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { cpu.poll(); pc = 0x44dae4; continue; }
  pc = 0x44dafc; continue;
 }
 0x44dafc => {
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
pub fn f_0044db10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44db10); }
 let mut pc: u32 = 0x44db10;
 loop { match pc {
 0x44db10 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c2454u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x5be864u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x5be850u32, v); }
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
pub fn f_0044db30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44db30); }
 let mut pc: u32 = 0x44db30;
 loop { match pc {
 0x44db30 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x5c2454u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub32(cpu.edx, 0x300u32); }
  if (cpu.sf != cpu.of) { pc = 0x44db87; continue; }
  pc = 0x44db45; continue;
 }
 0x44db45 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47caabu32; cpu.edx = v; }
  { let v = 0x47u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47ca90u32; cpu.push(v); }
  cpu.push(0x44db5a); f_00442884(cpu);
  { let v: u32 = 0x47caabu32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x47u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47cac0u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x44db75); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x44db87); f_0043e9ec(cpu);
  pc = 0x44db87; continue;
 }
 0x44db87 => {
  { let v: u32 = cpu.r32(0x5be850u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x44dba3; continue; }
  pc = 0x44db90; continue;
 }
 0x44db90 => {
  { let v: u32 = cpu.r32(0x5c2454u32); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = 0x5be854u32.wrapping_add(cpu.eax); cpu.ecx = v; }
  pc = 0x44dba5; continue;
 }
 0x44dba3 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  pc = 0x44dba5; continue;
 }
 0x44dba5 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.ecx), v); }
  { cpu.sub32(cpu.ecx, cpu.r32(0x5be850u32)); }
  if cpu.zf { pc = 0x44dbdd; continue; }
  pc = 0x44dbc8; continue;
 }
 0x44dbc8 => {
  { let v: u32 = cpu.r32(0x5c2454u32); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x44dc0e; continue; }
  pc = 0x44dbd2; continue;
 }
 0x44dbd2 => {
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x5c2454u32); cpu.edx = v; }
  pc = 0x44dc0e; continue;
 }
 0x44dbdd => {
  { let v: u32 = cpu.r32(0x5be864u32); cpu.edx = v; }
  { let v: u32 = 0x5be854u32; cpu.eax = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x44dbf6; continue; }
  pc = 0x44dbec; continue;
 }
 0x44dbec => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { cpu.poll(); pc = 0x44dbec; continue; }
  pc = 0x44dbf6; continue;
 }
 0x44dbf6 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x5be850u32); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x5c2454u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x5be850u32, v); }
  pc = 0x44dc0e; continue;
 }
 0x44dc0e => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5c2454u32, v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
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
pub fn f_0044dc20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44dc20); }
 let mut pc: u32 = 0x44dc20;
 loop { match pc {
 0x44dc20 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x5c2454u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x44dcb3; continue; }
  pc = 0x44dc35; continue;
 }
 0x44dc35 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x44dca4; continue; }
  pc = 0x44dc3d; continue;
 }
 0x44dc3d => {
  { let v: u32 = 0x5be854u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x44dc4f; continue; }
  pc = 0x44dc46; continue;
 }
 0x44dc46 => {
  { let v: u32 = 0x5c2440u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.cf { pc = 0x44dc97; continue; }
  pc = 0x44dc4f; continue;
 }
 0x44dc4f => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47caabu32; cpu.edx = v; }
  { let v = 0x82u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47ca90u32; cpu.push(v); }
  cpu.push(0x44dc67); f_00442884(cpu);
  { let v: u32 = 0x47caabu32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x82u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47cac0u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x44dc85); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x44dc97); f_0043e9ec(cpu);
  pc = 0x44dc97; continue;
 }
 0x44dc97 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x44dca4 => {
  { let v: u32 = 0x5be854u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x44dcb3 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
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
pub fn f_0044dcc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44dcc0); }
 let mut pc: u32 = 0x44dcc0;
 loop { match pc {
 0x44dcc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.esi); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x44dccf; continue; }
  pc = 0x44dccd; continue;
 }
 0x44dccd => {
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  pc = 0x44dccf; continue;
 }
 0x44dccf => {
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.esi); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x44dcdd; continue; }
  pc = 0x44dcdb; continue;
 }
 0x44dcdb => {
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  pc = 0x44dcdd; continue;
 }
 0x44dcdd => {
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x44dcec; continue; }
  pc = 0x44dcea; continue;
 }
 0x44dcea => {
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  pc = 0x44dcec; continue;
 }
 0x44dcec => {
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x44dcfb; continue; }
  pc = 0x44dcf9; continue;
 }
 0x44dcf9 => {
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  pc = 0x44dcfb; continue;
 }
 0x44dcfb => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { cpu.sub32(cpu.ecx, cpu.r32(0x8u32.wrapping_add(cpu.eax))); }
  if (cpu.sf == cpu.of) { pc = 0x44dd0f; continue; }
  pc = 0x44dd05; continue;
 }
 0x44dd05 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x44dd1e; continue; }
  pc = 0x44dd0f; continue;
 }
 0x44dd0f => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x44dd11; continue;
 }
 0x44dd11 => {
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
 0x44dd1e => {
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.poll(); pc = 0x44dd11; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0044dd28(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44dd28); }
 let mut pc: u32 = 0x44dd28;
 loop { match pc {
 0x44dd28 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x44dd37; continue; }
  pc = 0x44dd35; continue;
 }
 0x44dd35 => {
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  pc = 0x44dd37; continue;
 }
 0x44dd37 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x44dd45; continue; }
  pc = 0x44dd43; continue;
 }
 0x44dd43 => {
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  pc = 0x44dd45; continue;
 }
 0x44dd45 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.esi); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x44dd54; continue; }
  pc = 0x44dd52; continue;
 }
 0x44dd52 => {
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  pc = 0x44dd54; continue;
 }
 0x44dd54 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x44dd63; continue; }
  pc = 0x44dd61; continue;
 }
 0x44dd61 => {
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  pc = 0x44dd63; continue;
 }
 0x44dd63 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { cpu.sub32(cpu.ecx, cpu.r32(0x8u32.wrapping_add(cpu.eax))); }
  if (cpu.sf == cpu.of) { pc = 0x44dd77; continue; }
  pc = 0x44dd6d; continue;
 }
 0x44dd6d => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x44dd86; continue; }
  pc = 0x44dd77; continue;
 }
 0x44dd77 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x44dd79; continue;
 }
 0x44dd79 => {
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
 0x44dd86 => {
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.poll(); pc = 0x44dd79; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0044dd90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44dd90); }
 let mut pc: u32 = 0x44dd90;
 loop { match pc {
 0x44dd90 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.esi); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x44dd9f; continue; }
  pc = 0x44dd9d; continue;
 }
 0x44dd9d => {
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  pc = 0x44dd9f; continue;
 }
 0x44dd9f => {
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.esi); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x44ddad; continue; }
  pc = 0x44ddab; continue;
 }
 0x44ddab => {
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  pc = 0x44ddad; continue;
 }
 0x44ddad => {
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x44ddbc; continue; }
  pc = 0x44ddba; continue;
 }
 0x44ddba => {
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  pc = 0x44ddbc; continue;
 }
 0x44ddbc => {
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x44ddcb; continue; }
  pc = 0x44ddc9; continue;
 }
 0x44ddc9 => {
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  pc = 0x44ddcb; continue;
 }
 0x44ddcb => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { cpu.sub32(cpu.ecx, cpu.r32(0x8u32.wrapping_add(cpu.eax))); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x44dddf; continue; }
  pc = 0x44ddd5; continue;
 }
 0x44ddd5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (cpu.sf == cpu.of) { pc = 0x44ddee; continue; }
  pc = 0x44dddf; continue;
 }
 0x44dddf => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x44dde1; continue;
 }
 0x44dde1 => {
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
 0x44ddee => {
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.poll(); pc = 0x44dde1; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0044ddf8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44ddf8); }
 let mut pc: u32 = 0x44ddf8;
 loop { match pc {
 0x44ddf8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x28u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x44df10; continue; }
  pc = 0x44de14; continue;
 }
 0x44de14 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x44de2b; continue; }
  pc = 0x44de18; continue;
 }
 0x44de18 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x44de2b; continue; }
  pc = 0x44de1f; continue;
 }
 0x44de1f => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax | 0x200u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.ebx), v); }
  pc = 0x44de2b; continue;
 }
 0x44de2b => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, 0x80u32); }
  if cpu.zf { pc = 0x44de49; continue; }
  pc = 0x44de36; continue;
 }
 0x44de36 => {
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x44de49; continue; }
  pc = 0x44de3d; continue;
 }
 0x44de3d => {
  { let v: u32 = cpu.eax | 0x200u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  pc = 0x44de49; continue;
 }
 0x44de49 => {
  { cpu.and32(cpu.eax, 0x200u32); }
  if cpu.zf { pc = 0x44df06; continue; }
  pc = 0x44de55; continue;
 }
 0x44de55 => {
  { let v: u32 = 0x14u32.wrapping_add(cpu.ebx); cpu.edx = v; }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x44de62); f_0044dcc0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x44de6e; continue; }
  pc = 0x44de66; continue;
 }
 0x44de66 => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  cpu.push(0x44de6e); f_0044db30(cpu);
  pc = 0x44de6e; continue;
 }
 0x44de6e => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, 0x100u32); }
  if !cpu.zf { pc = 0x44de95; continue; }
  pc = 0x44de79; continue;
 }
 0x44de79 => {
  { let v: u32 = cpu.r16(0xau32.wrapping_add(cpu.ebx)) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r16(0xeu32.wrapping_add(cpu.ebx)) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x44dea6; continue;
 }
 0x44de95 => {
  { let v: u32 = cpu.r16(0xau32.wrapping_add(cpu.ebx)) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r16(0xeu32.wrapping_add(cpu.ebx)) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x44dea6; continue;
 }
 0x44dea6 => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x44dec6); f_0044dcc0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x44deda; continue; }
  pc = 0x44deca; continue;
 }
 0x44deca => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.ebx), v); }
  pc = 0x44defa; continue;
 }
 0x44deda => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  cpu.push(0x44dee2); f_0044db30(cpu);
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.ebx), v); }
  pc = 0x44defa; continue;
 }
 0x44defa => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xfffffdffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.ebx), v); }
  pc = 0x44df06; continue;
 }
 0x44df06 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { cpu.poll(); pc = 0x44de14; continue; }
  pc = 0x44df10; continue;
 }
 0x44df10 => {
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
pub fn f_0044df1c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44df1c); }
 let mut pc: u32 = 0x44df1c;
 loop { match pc {
 0x44df1c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { cpu.sub32(cpu.r32(0x5c2454u32), 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x44dfa3; continue; }
  pc = 0x44df33; continue;
 }
 0x44df33 => {
  { let v: u32 = 0x5be854u32; cpu.eax = v; }
  { let v: u32 = 0x5be854u32; cpu.esi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x44dfa3; continue; }
  pc = 0x44df45; continue;
 }
 0x44df45 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x44df9c; continue; }
  pc = 0x44df52; continue;
 }
 0x44df52 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x44df5e); f_0044dd90(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x44df69; continue; }
  pc = 0x44df62; continue;
 }
 0x44df62 => {
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  pc = 0x44df98; continue;
 }
 0x44df69 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x44df74); f_0044dd28(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x5be850u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x5c2454u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x5be850u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x5c2454u32, v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  pc = 0x44df98; continue;
 }
 0x44df98 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { cpu.poll(); pc = 0x44df52; continue; }
  pc = 0x44df9c; continue;
 }
 0x44df9c => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { cpu.poll(); pc = 0x44df45; continue; }
  pc = 0x44dfa3; continue;
 }
 0x44dfa3 => {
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
pub fn f_0044dfb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44dfb0); }
 let mut pc: u32 = 0x44dfb0;
 loop { match pc {
 0x44dfb0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x38u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, 0x100u32); }
  if !cpu.zf { pc = 0x44dfda; continue; }
  pc = 0x44dfc5; continue;
 }
 0x44dfc5 => {
  { let v: u32 = cpu.r16(0xau32.wrapping_add(cpu.eax)) as i16 as i32 as u32; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.r16(0xeu32.wrapping_add(cpu.eax)) as i16 as i32 as u32; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.edx); cpu.ebx = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.edi); cpu.edx = v; }
  pc = 0x44dfe2; continue;
 }
 0x44dfda => {
  { let v: u32 = cpu.r16(0xau32.wrapping_add(cpu.eax)) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r16(0xeu32.wrapping_add(cpu.eax)) as i16 as i32 as u32; cpu.ebx = v; }
  pc = 0x44dfe2; continue;
 }
 0x44dfe2 => {
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.add32(cpu.edi, cpu.r32(0x30u32.wrapping_add(cpu.eax))); cpu.edi = v; }
  if (cpu.sf != cpu.of) { pc = 0x44e0f9; continue; }
  pc = 0x44dfed; continue;
 }
 0x44dfed => {
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.esi, cpu.r32(0x34u32.wrapping_add(cpu.eax))); cpu.esi = v; }
  if (cpu.sf != cpu.of) { pc = 0x44e0ed; continue; }
  pc = 0x44dff8; continue;
 }
 0x44dff8 => {
  { let v: u32 = cpu.sub32(cpu.esi, cpu.r32(0xcu32.wrapping_add(cpu.ecx))); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf == cpu.of) { pc = 0x44e007; continue; }
  pc = 0x44e000; continue;
 }
 0x44e000 => {
  { let v: u32 = 0x0u32; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x44e007; continue;
 }
 0x44e007 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { let v: u32 = cpu.sub32(cpu.edi, cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf == cpu.of) { pc = 0x44e018; continue; }
  pc = 0x44e011; continue;
 }
 0x44e011 => {
  { let v: u32 = 0x0u32; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x44e018; continue;
 }
 0x44e018 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { let v: u32 = cpu.sub32(cpu.esi, cpu.ebx); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf != cpu.of) { pc = 0x44e027; continue; }
  pc = 0x44e022; continue;
 }
 0x44e022 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.ebx = v; }
  pc = 0x44e02e; continue;
 }
 0x44e027 => {
  { let v: u32 = 0x0u32; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x44e02e; continue;
 }
 0x44e02e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { let v: u32 = cpu.sub32(cpu.esi, cpu.edx); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf != cpu.of) { pc = 0x44e03b; continue; }
  pc = 0x44e037; continue;
 }
 0x44e037 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  pc = 0x44e042; continue;
 }
 0x44e03b => {
  { let v: u32 = 0x0u32; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x44e042; continue;
 }
 0x44e042 => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.edi); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.add32(cpu.edi, cpu.esi); cpu.edi = v; }
  if !cpu.zf { pc = 0x44e05e; continue; }
  pc = 0x44e056; continue;
 }
 0x44e056 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffc8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x44e079; continue;
 }
 0x44e05e => {
  { cpu.sub32(cpu.ecx, cpu.r32(0x30u32.wrapping_add(cpu.eax))); }
  if (cpu.sf == cpu.of) { pc = 0x44e0e1; continue; }
  pc = 0x44e067; continue;
 }
 0x44e067 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x34u32.wrapping_add(cpu.eax))); }
  if (cpu.sf == cpu.of) { pc = 0x44e0d5; continue; }
  pc = 0x44e070; continue;
 }
 0x44e070 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx | 0x40u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffc8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x44e079; continue;
 }
 0x44e079 => {
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xfffffff6u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = cpu.r16(0x28u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = cpu.r16(0x2au32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0xffffffceu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, 0x800u32); }
  if cpu.zf { pc = 0x44e0cb; continue; }
  pc = 0x44e0b4; continue;
 }
 0x44e0b4 => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  cpu.push(0x44e0bf); f_00429430(cpu);
  pc = 0x44e0bf; continue;
 }
 0x44e0bf => {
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
 0x44e0cb => {
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  cpu.push(0x44e0d3); f_00423524(cpu);
  cpu.poll(); pc = 0x44e0bf; continue;
 }
 0x44e0d5 => {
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
 0x44e0e1 => {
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
 0x44e0ed => {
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
 0x44e0f9 => {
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
pub fn f_0044e110(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44e110); }
 let mut pc: u32 = 0x44e110;
 loop { match pc {
 0x44e110 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x5bdd44u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x44e12a; continue; }
  pc = 0x44e11c; continue;
 }
 0x44e11c => {
  { let v: u32 = 0x1000100u32; cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x44e12a => {
  { let v: u32 = 0x2000200u32; cpu.eax = v; }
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
pub fn f_0044e138(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44e138); }
 let mut pc: u32 = 0x44e138;
 loop { match pc {
 0x44e138 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x5bdd44u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x44e152; continue; }
  pc = 0x44e144; continue;
 }
 0x44e144 => {
  { let v: u32 = 0x2000200u32; cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x44e152 => {
  { let v: u32 = 0x4000400u32; cpu.eax = v; }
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
pub fn f_0044e160(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44e160); }
 let mut pc: u32 = 0x44e160;
 loop { match pc {
 0x44e160 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c2474u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c9078u32, v); }
  { cpu.sub32(cpu.edx, 0x1u32); }
  if !cpu.zf { pc = 0x44e186; continue; }
  pc = 0x44e175; continue;
 }
 0x44e175 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c2474u32, v); }
  cpu.push(0x44e181); f_0044e5f8(cpu);
  cpu.push(0x44e186); f_0045ef30(cpu);
  pc = 0x44e186; continue;
 }
 0x44e186 => {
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
pub fn f_0044e190(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44e190); }
 let mut pc: u32 = 0x44e190;
 loop { match pc {
 0x44e190 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c9078u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x5c2474u32, v); }
  cpu.push(0x44e1a4); f_0044e5f8(cpu);
  cpu.push(0x44e1a9); f_0045ef30(cpu);
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c2470u32, v); }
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
pub fn f_0044e1bc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44e1bc); }
 let mut pc: u32 = 0x44e1bc;
 loop { match pc {
 0x44e1bc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c2474u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c9078u32, v); }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x44e202; continue; }
  pc = 0x44e1d0; continue;
 }
 0x44e1d0 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c2470u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c2474u32, v); }
  { cpu.sub32(cpu.edx, 0x1u32); }
  if !cpu.zf { pc = 0x44e1ef; continue; }
  pc = 0x44e1e5; continue;
 }
 0x44e1e5 => {
  { let v: u32 = 0x0u32; cpu.w32(0x5c2470u32, v); }
  pc = 0x44e1ef; continue;
 }
 0x44e1ef => {
  cpu.push(0x44e1f4); f_0044e674(cpu);
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.push(0x44e1fe); f_00436108(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x44e20b; continue; }
  pc = 0x44e202; continue;
 }
 0x44e202 => {
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x44e20b => {
  cpu.push(0x44e210); f_0045ef6c(cpu);
  cpu.poll(); pc = 0x44e202; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0044e214(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44e214); }
 let mut pc: u32 = 0x44e214;
 loop { match pc {
 0x44e214 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0x5c2474u32), 0x1u32); }
  if !cpu.zf { pc = 0x44e233; continue; }
  pc = 0x44e220; continue;
 }
 0x44e220 => {
  cpu.push(0x44e225); f_0044e160(cpu);
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x44e233 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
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
pub fn f_0044e240(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44e240); }
 let mut pc: u32 = 0x44e240;
 loop { match pc {
 0x44e240 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x5c2474u32); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.edx, 0x1u32); }
  { let v: u8 = (cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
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
pub fn f_0044e25c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44e25c); }
 let mut pc: u32 = 0x44e25c;
 loop { match pc {
 0x44e25c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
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
pub fn f_0044e270(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44e270); }
 let mut pc: u32 = 0x44e270;
 loop { match pc {
 0x44e270 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x5c25d0u32); cpu.eax = v; }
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
pub fn f_0044e284(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44e284); }
 let mut pc: u32 = 0x44e284;
 loop { match pc {
 0x44e284 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x44e2c3; continue; }
  pc = 0x44e28e; continue;
 }
 0x44e28e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = 0x18u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v = cpu.ecx; cpu.div32(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x5c25bcu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c25b8u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  cpu.push(0x44e2ba); f_0044c73c(cpu);
  pc = 0x44e2ba; continue;
 }
 0x44e2ba => {
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x44e2c3 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x5c25bcu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c25b8u32); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x44e2df); f_0044c73c(cpu);
  cpu.poll(); pc = 0x44e2ba; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0044e2e4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44e2e4); }
 let mut pc: u32 = 0x44e2e4;
 loop { match pc {
 0x44e2e4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0x5c25bcu32; cpu.eax = v; }
  cpu.push(0x44e2f1); f_0044c790(cpu);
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
pub fn f_0044e2fc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44e2fc); }
 let mut pc: u32 = 0x44e2fc;
 loop { match pc {
 0x44e2fc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  cpu.push(0x44e310); f_0043fc14(cpu);
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x0u32); }
  if (cpu.sf != cpu.of) { pc = 0x44e338; continue; }
  pc = 0x44e321; continue;
 }
 0x44e321 => {
  { cpu.sub32(cpu.eax, 0x27fu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x44e338; continue; }
  pc = 0x44e329; continue;
 }
 0x44e329 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x0u32); }
  if (cpu.sf != cpu.of) { pc = 0x44e338; continue; }
  pc = 0x44e330; continue;
 }
 0x44e330 => {
  { cpu.sub32(cpu.eax, 0x1afu32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x44e347; continue; }
  pc = 0x44e338; continue;
 }
 0x44e338 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x44e33a; continue;
 }
 0x44e33a => {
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
 0x44e347 => {
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.poll(); pc = 0x44e33a; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0044e350(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44e350); }
 let mut pc: u32 = 0x44e350;
 loop { match pc {
 0x44e350 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x44e364; continue; }
  pc = 0x44e360; continue;
 }
 0x44e360 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x44e382; continue; }
  pc = 0x44e364; continue;
 }
 0x44e364 => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  cpu.push(0x44e36f); f_0044e2fc(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x44e382; continue; }
  pc = 0x44e373; continue;
 }
 0x44e373 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.esi); cpu.edx = v; }
  cpu.push(0x44e382); f_0043fc54(cpu);
  pc = 0x44e382; continue;
 }
 0x44e382 => {
  cpu.push(0x44e387); f_0044e8e8(cpu);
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
pub fn f_0044e394(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44e394); }
 let mut pc: u32 = 0x44e394;
 loop { match pc {
 0x44e394 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x44e3b0); f_0044cc10(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.ecx); cpu.esi = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.eax); cpu.ebx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  cpu.push(0x44e3c3); f_0044e3d0(cpu);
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
pub fn f_0044e3d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44e3d0); }
 let mut pc: u32 = 0x44e3d0;
 loop { match pc {
 0x44e3d0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  cpu.push(0x44e3e7); f_0044e2fc(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x44e3fb; continue; }
  pc = 0x44e3eb; continue;
 }
 0x44e3eb => {
  cpu.push(0x44e3f0); f_0044e8e8(cpu);
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x44e3fb => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  cpu.push(0x44e404); f_0043fc54(cpu);
  { let v: u32 = cpu.esi; cpu.w32(0x5c25b4u32, v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x5c25b0u32, v); }
  cpu.poll(); pc = 0x44e3eb; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0044e414(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44e414); }
 let mut pc: u32 = 0x44e414;
 loop { match pc {
 0x44e414 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x5c25b8u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  if !cpu.zf { pc = 0x44e452; continue; }
  pc = 0x44e42d; continue;
 }
 0x44e42d => {
  cpu.push(0x44e432); f_0045c584(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x44e485; continue; }
  pc = 0x44e43a; continue;
 }
 0x44e43a => {
  cpu.push(0x44e43f); f_0045c584(cpu);
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x44e449); f_0045c598(cpu);
  { let v: u32 = cpu.r32(0x5c25b8u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { cpu.poll(); pc = 0x44e42d; continue; }
  pc = 0x44e452; continue;
 }
 0x44e452 => {
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x44e45b); f_00454e58(cpu);
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x44e479; continue; }
  pc = 0x44e45f; continue;
 }
 0x44e45f => {
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x44e46f); f_0044cc10(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x44e479; continue;
 }
 0x44e479 => {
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
 0x44e485 => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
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
pub fn f_0044e4a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44e4a0); }
 let mut pc: u32 = 0x44e4a0;
 loop { match pc {
 0x44e4a0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x5c25acu32); cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  if cpu.zf { pc = 0x44e58d; continue; }
  pc = 0x44e4c0; continue;
 }
 0x44e4c0 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.esi.wrapping_mul(2)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x5c24d0u32.wrapping_add(cpu.ebx.wrapping_mul(8))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x44e4e4; continue; }
  pc = 0x44e4ce; continue;
 }
 0x44e4ce => {
  { let v: u32 = 0x8u32; cpu.eax = v; }
  cpu.push(0x44e4d8); f_0044cf90(cpu);
  { let v: u32 = cpu.r32(0x5c24d0u32.wrapping_add(cpu.ebx.wrapping_mul(8))); cpu.edx = v; }
  cpu.push(0x44e4e4); f_004540fc(cpu);
  pc = 0x44e4e4; continue;
 }
 0x44e4e4 => {
  { let v: u32 = 0xbu32; cpu.eax = v; }
  cpu.push(0x44e4ee); f_0044ab74(cpu);
  cpu.push(0x44e4f3); f_00440f70(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edi).wrapping_add(cpu.esi.wrapping_mul(8))); cpu.eax = v; }
  cpu.push(0x44e4fe); f_00440f70(cpu);
  cpu.push(0x44e503); f_00453ff0(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x5c24d0u32.wrapping_add(cpu.ebx.wrapping_mul(8)), v); }
  { let v: u32 = 0x8u32; cpu.eax = v; }
  cpu.push(0x44e514); f_0044cf90(cpu);
  { let v: u32 = cpu.r32(0x5c24d0u32.wrapping_add(cpu.ebx.wrapping_mul(8))); cpu.edx = v; }
  cpu.push(0x44e520); f_00454080(cpu);
  { let v: u32 = cpu.r32(0x5c24d0u32.wrapping_add(cpu.ebx.wrapping_mul(8))); cpu.eax = v; }
  { let v: u32 = 0x3e7u32; cpu.edx = v; }
  cpu.push(0x44e531); f_004545b0(cpu);
  { let v: u32 = cpu.r32(0x5c24d0u32.wrapping_add(cpu.ebx.wrapping_mul(8))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  cpu.push(0x44e543); f_004543ec(cpu);
  { let v: u32 = 0x18u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5c24d0u32.wrapping_add(cpu.ebx.wrapping_mul(8))); cpu.ebx = v; }
  { let v = cpu.ecx; cpu.div32(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.edi).wrapping_add(cpu.esi.wrapping_mul(8))); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = 0x5c24bcu32.wrapping_add(cpu.eax); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x44e57a); f_0044c73c(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x44e581); f_0044c790(cpu);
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
 0x44e58d => {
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
pub fn f_0044e59c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44e59c); }
 let mut pc: u32 = 0x44e59c;
 loop { match pc {
 0x44e59c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x5c25b8u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x44e5c4; continue; }
  pc = 0x44e5a8; continue;
 }
 0x44e5a8 => {
  { let v: u32 = 0xbu32; cpu.eax = v; }
  cpu.push(0x44e5b2); f_0044ab74(cpu);
  cpu.push(0x44e5b7); f_00440f70(cpu);
  { let v: u32 = 0x8u32.wrapping_add(cpu.eax); cpu.edx = v; }
  cpu.push(0x44e5bf); f_0044e284(cpu);
  cpu.push(0x44e5c4); f_0044e2e4(cpu);
  pc = 0x44e5c4; continue;
 }
 0x44e5c4 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c25d0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x5c24b8u32, v); }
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
pub fn f_0044e5dc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44e5dc); }
 let mut pc: u32 = 0x44e5dc;
 loop { match pc {
 0x44e5dc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x5c25b8u32); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x44e5ee; continue; }
  pc = 0x44e5e9; continue;
 }
 0x44e5e9 => {
  cpu.push(0x44e5ee); f_0044e284(cpu);
  pc = 0x44e5ee; continue;
 }
 0x44e5ee => {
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
pub fn f_0044e5f8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44e5f8); }
 let mut pc: u32 = 0x44e5f8;
 loop { match pc {
 0x44e5f8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5c25b8u32); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5c25d0u32, v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x44e618; continue; }
  pc = 0x44e613; continue;
 }
 0x44e613 => {
  cpu.push(0x44e618); f_00454178(cpu);
  pc = 0x44e618; continue;
 }
 0x44e618 => {
  { let v: u32 = cpu.r32(0x5c24b4u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x44e626; continue; }
  pc = 0x44e621; continue;
 }
 0x44e621 => {
  cpu.push(0x44e626); f_00454178(cpu);
  pc = 0x44e626; continue;
 }
 0x44e626 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x5c25acu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x44e668; continue; }
  pc = 0x44e632; continue;
 }
 0x44e632 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x44e636; continue;
 }
 0x44e636 => {
  { let v: u32 = cpu.r32(0x5c24d0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x44e660; continue; }
  pc = 0x44e640; continue;
 }
 0x44e640 => {
  { let v: u32 = 0x8u32; cpu.eax = v; }
  cpu.push(0x44e64a); f_0044cf90(cpu);
  { let v: u32 = cpu.r32(0x5c24d0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  cpu.push(0x44e655); f_004540fc(cpu);
  { let v: u32 = cpu.edi; cpu.w32(0x5c24d0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x5c25acu32); cpu.eax = v; }
  pc = 0x44e660; continue;
 }
 0x44e660 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x18u32); cpu.ebx = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x44e636; continue; }
  pc = 0x44e668; continue;
 }
 0x44e668 => {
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
pub fn f_0044e674(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44e674); }
 let mut pc: u32 = 0x44e674;
 loop { match pc {
 0x44e674 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c25d0u32, v); }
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
pub fn f_0044e688(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44e688); }
 let mut pc: u32 = 0x44e688;
 loop { match pc {
 0x44e688 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c24b8u32, v); }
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
pub fn f_0044e69c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44e69c); }
 let mut pc: u32 = 0x44e69c;
 loop { match pc {
 0x44e69c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5c24b0u32, v); }
  { let v: u32 = cpu.r32(0x5c25acu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x44e6f0; continue; }
  pc = 0x44e6ba; continue;
 }
 0x44e6ba => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x44e6be; continue;
 }
 0x44e6be => {
  { let v: u32 = cpu.r32(0x5c24d0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x44e6e8; continue; }
  pc = 0x44e6c8; continue;
 }
 0x44e6c8 => {
  { let v: u32 = 0x8u32; cpu.eax = v; }
  cpu.push(0x44e6d2); f_0044cf90(cpu);
  { let v: u32 = cpu.r32(0x5c24d0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  cpu.push(0x44e6dd); f_004540fc(cpu);
  { let v: u32 = cpu.edi; cpu.w32(0x5c24d0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x5c25acu32); cpu.eax = v; }
  pc = 0x44e6e8; continue;
 }
 0x44e6e8 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x18u32); cpu.ebx = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x44e6be; continue; }
  pc = 0x44e6f0; continue;
 }
 0x44e6f0 => {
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
pub fn f_0044e6fc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44e6fc); }
 let mut pc: u32 = 0x44e6fc;
 loop { match pc {
 0x44e6fc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c24b0u32, v); }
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
pub fn f_0044e710(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44e710); }
 let mut pc: u32 = 0x44e710;
 loop { match pc {
 0x44e710 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  cpu.push(0x44e727); f_00440f70(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = 0x8u32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ebx); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x44e73b); f_00440f70(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  cpu.push(0x44e745); f_00440f70(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  cpu.push(0x44e74c); f_00440f70(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x44e76c; continue; }
  pc = 0x44e752; continue;
 }
 0x44e752 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x44e77a; continue; }
  pc = 0x44e756; continue;
 }
 0x44e756 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x44e77a; continue; }
  pc = 0x44e75d; continue;
 }
 0x44e75d => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x44e76c; continue;
 }
 0x44e76c => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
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
 0x44e77a => {
  { let v: u32 = 0x47caf0u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x44e78c); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  cpu.poll(); pc = 0x44e75d; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0044e794(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44e794); }
 let mut pc: u32 = 0x44e794;
 loop { match pc {
 0x44e794 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x5c24b4u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x44e7bf; continue; }
  pc = 0x44e7a0; continue;
 }
 0x44e7a0 => {
  { let v: u32 = 0x8u32; cpu.eax = v; }
  cpu.push(0x44e7aa); f_0044cf90(cpu);
  { let v: u32 = cpu.r32(0x5c24b4u32); cpu.edx = v; }
  cpu.push(0x44e7b5); f_004540fc(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x5c24b4u32, v); }
  pc = 0x44e7bf; continue;
 }
 0x44e7bf => {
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
pub fn f_0044e7c8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44e7c8); }
 let mut pc: u32 = 0x44e7c8;
 loop { match pc {
 0x44e7c8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ebx = v; }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  cpu.push(0x44e7e2); f_0044e414(cpu);
  cpu.push(0x44e7e7); f_0044e794(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x44e7fa); f_0044e710(cpu);
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.eax)) as i16 as i32 as u32; cpu.ebx = v; }
  { let v: u32 = cpu.r16(0x4u32.wrapping_add(cpu.eax)) as i16 as i32 as u32; cpu.esi = v; }
  { let v: u32 = cpu.add32(cpu.ebx, 0x80000000u32); cpu.ebx = v; }
  { let v: u32 = cpu.adc32(cpu.ebx, 0x80000000u32); cpu.ebx = v; }
  { let v: u32 = cpu.sar32(cpu.ebx, 1u32); cpu.ebx = v; }
  { let v: u32 = cpu.shl32(cpu.ebx, 16u32); cpu.ebx = v; }
  { let v: u32 = cpu.sar32(cpu.ebx, 16u32); cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.esi); cpu.ebx = v; }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x5c24acu32, v); }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u32 = cpu.r16(0x6u32.wrapping_add(cpu.eax)) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.edx, 0x80000000u32); cpu.edx = v; }
  { let v: u32 = cpu.adc32(cpu.edx, 0x80000000u32); cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 1u32); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 16u32); cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 16u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x5c24a8u32, v); }
  cpu.push(0x44e853); f_00453ff0(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x5c24b4u32, v); }
  { let v: u32 = 0x8u32; cpu.eax = v; }
  cpu.push(0x44e862); f_0044cf90(cpu);
  { let v: u32 = cpu.r32(0x5c24b4u32); cpu.edx = v; }
  cpu.push(0x44e86d); f_00454080(cpu);
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = 0x18u32; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = 0x5c2494u32; cpu.esi = v; }
  { let v = cpu.ebx; cpu.div32(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x5c24b4u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  cpu.push(0x44e899); f_0044c73c(cpu);
  { let v: u32 = cpu.r16(0x5c24acu32) as i16 as i32 as u32; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r16(0x5c24a8u32) as i16 as i32 as u32; cpu.esi = v; }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x5c24b4u32); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ebx); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.esi); cpu.ecx = v; }
  cpu.push(0x44e8bb); f_004543ec(cpu);
  { let v: u32 = cpu.r32(0x5c24b4u32); cpu.eax = v; }
  { let v: u32 = 0x3deu32; cpu.edx = v; }
  cpu.push(0x44e8ca); f_004545b0(cpu);
  { cpu.sub32(cpu.r32(0x5c25d0u32), 0x1u32); }
  if !cpu.zf { pc = 0x44e8dd; continue; }
  pc = 0x44e8d3; continue;
 }
 0x44e8d3 => {
  { let v: u32 = cpu.r32(0x5c24b4u32); cpu.eax = v; }
  cpu.push(0x44e8dd); f_00454178(cpu);
  pc = 0x44e8dd; continue;
 }
 0x44e8dd => {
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
pub fn f_0044e8e8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44e8e8); }
 let mut pc: u32 = 0x44e8e8;
 loop { match pc {
 0x44e8e8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ebx = v; }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  cpu.push(0x44e8fd); f_0043fc14(cpu);
  { let v: u32 = cpu.r16(0xfffffff0u32.wrapping_add(cpu.ebp)) as i16 as i32 as u32; cpu.esi = v; }
  { let v: u32 = cpu.r16(0xfffffff4u32.wrapping_add(cpu.ebp)) as i16 as i32 as u32; cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.shl32(cpu.esi, 16u32); cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.edi, 16u32); cpu.edi = v; }
  cpu.push(0x44e91a); f_0043e890(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x44e99b; continue; }
  pc = 0x44e922; continue;
 }
 0x44e922 => {
  { let v: u32 = cpu.r32(0x5b9aa4u32); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x44e99b; continue; }
  pc = 0x44e930; continue;
 }
 0x44e930 => {
  { cpu.and32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x44e940; continue; }
  pc = 0x44e938; continue;
 }
 0x44e938 => {
  { let v: u32 = cpu.r32(0x5c2490u32); cpu.edx = v; }
  pc = 0x44e950; continue;
 }
 0x44e940 => {
  { let v: u32 = cpu.r32(0x5c2490u32); cpu.edx = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.edx); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 16u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x44e950; continue;
 }
 0x44e950 => {
  { cpu.and32(cpu.eax, 0x2u32); }
  if cpu.zf { pc = 0x44e960; continue; }
  pc = 0x44e958; continue;
 }
 0x44e958 => {
  { let v: u32 = cpu.esi.wrapping_add(cpu.edx); cpu.esi = v; }
  { let v: u32 = cpu.sar32(cpu.esi, 16u32); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x44e960; continue;
 }
 0x44e960 => {
  { cpu.and32(cpu.eax, 0x4u32); }
  if cpu.zf { pc = 0x44e972; continue; }
  pc = 0x44e968; continue;
 }
 0x44e968 => {
  { let v: u32 = cpu.edi.wrapping_sub(cpu.edx); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 16u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x44e972; continue;
 }
 0x44e972 => {
  { cpu.and32(cpu.eax, 0x8u32); }
  if cpu.zf { pc = 0x44e982; continue; }
  pc = 0x44e97a; continue;
 }
 0x44e97a => {
  { let v: u32 = cpu.edi.wrapping_add(cpu.edx); cpu.edi = v; }
  { let v: u32 = cpu.sar32(cpu.edi, 16u32); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x44e982; continue;
 }
 0x44e982 => {
  { let v: u32 = cpu.edx.wrapping_add(0xa000u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5c2490u32, v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  cpu.push(0x44e999); f_0043fc54(cpu);
  pc = 0x44e9a5; continue;
 }
 0x44e99b => {
  { let v: u32 = 0x10000u32; cpu.w32(0x5c2490u32, v); }
  pc = 0x44e9a5; continue;
 }
 0x44e9a5 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  cpu.push(0x44e9ad); f_0043fc14(cpu);
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c25b4u32); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if !cpu.zf { pc = 0x44e9cb; continue; }
  pc = 0x44e9ba; continue;
 }
 0x44e9ba => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c25b0u32); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if cpu.zf { pc = 0x44ea27; continue; }
  pc = 0x44e9cb; continue;
 }
 0x44e9cb => {
  cpu.push(0x44e9d0); f_004625a8(cpu);
  { let v: u32 = cpu.r32(0x5bdd54u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x44ea27; continue; }
  pc = 0x44e9d9; continue;
 }
 0x44e9d9 => {
  { let v: u32 = cpu.r32(0x5c24b0u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x44ea27; continue; }
  pc = 0x44e9e2; continue;
 }
 0x44e9e2 => {
  { let v: u32 = cpu.r32(0x5c25d0u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x44ea27; continue; }
  pc = 0x44e9eb; continue;
 }
 0x44e9eb => {
  { let v: u32 = cpu.r32(0x5c248cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c25b4u32); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x5c25b0u32); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x5c248cu32, v); }
  cpu.push(0x44ea0e); f_0044e4a0(cpu);
  { let v: u32 = cpu.r32(0x5c25acu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c248cu32); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if !cpu.zf { pc = 0x44ea27; continue; }
  pc = 0x44ea1d; continue;
 }
 0x44ea1d => {
  { let v: u32 = 0x0u32; cpu.w32(0x5c248cu32, v); }
  pc = 0x44ea27; continue;
 }
 0x44ea27 => {
  { let v: u32 = cpu.r32(0x5c25b8u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x44ea35; continue; }
  pc = 0x44ea30; continue;
 }
 0x44ea30 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x44ea43; continue;
 }
 0x44ea35 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  cpu.push(0x44ea40); f_004543ec(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x44ea43; continue;
 }
 0x44ea43 => {
  { let v: u32 = cpu.r32(0x5c24b4u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x44ea91; continue; }
  pc = 0x44ea50; continue;
 }
 0x44ea50 => {
  { let v: u32 = cpu.r32(0x5c25b4u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5c25b0u32); cpu.eax = v; }
  pc = 0x44ea5b; continue;
 }
 0x44ea5b => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.edx); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  cpu.push(0x44ea75); f_00435e78(cpu);
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c25b4u32, v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c25b0u32, v); }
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
 0x44ea91 => {
  { let v: u32 = cpu.r16(0x5c24acu32) as i16 as i32 as u32; cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r16(0x5c24a8u32) as i16 as i32 as u32; cpu.edi = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.edi); cpu.ecx = v; }
  cpu.push(0x44eaab); f_004543ec(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x5c25b0u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c25b4u32); cpu.edx = v; }
  cpu.poll(); pc = 0x44ea5b; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0044eabc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44eabc); }
 let mut pc: u32 = 0x44eabc;
 loop { match pc {
 0x44eabc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0xbu32; cpu.eax = v; }
  cpu.push(0x44eacd); f_0044ab74(cpu);
  cpu.push(0x44ead2); f_00440f70(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x8u32); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x44eae1); f_00440f70(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  cpu.push(0x44eae8); f_0044dad8(cpu);
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x44eaef); f_00453ff0(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x5c25b8u32, v); }
  { let v: u32 = 0x8u32; cpu.eax = v; }
  cpu.push(0x44eafe); f_0044cf90(cpu);
  { let v: u32 = cpu.r32(0x5c25b8u32); cpu.edx = v; }
  cpu.push(0x44eb09); f_00454080(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  cpu.push(0x44eb12); f_0044e284(cpu);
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
pub fn f_0044eb20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44eb20); }
 let mut pc: u32 = 0x44eb20;
 loop { match pc {
 0x44eb20 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  cpu.push(0x44eb2e); f_0043fc14(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x44eb42; continue; }
  pc = 0x44eb32; continue;
 }
 0x44eb32 => {
  { let v: u32 = 0x13fu32; cpu.eax = v; }
  { let v: u32 = 0xd7u32; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x44eb42; continue;
 }
 0x44eb42 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x5c25b8u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x5c25b4u32, v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x5c25b0u32, v); }
  { let v: u32 = 0x3e8u32; cpu.edx = v; }
  cpu.push(0x44eb63); f_004545b0(cpu);
  cpu.push(0x44eb68); f_0044e8e8(cpu);
  { let v: u32 = cpu.r32(0x5c25b8u32); cpu.eax = v; }
  cpu.push(0x44eb72); f_00454178(cpu);
  { let v: u32 = 0x10000u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c2490u32, v); }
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
pub fn f_0044eb88(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44eb88); }
 let mut pc: u32 = 0x44eb88;
 loop { match pc {
 0x44eb88 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x5c2488u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x44ebde; continue; }
  pc = 0x44eb94; continue;
 }
 0x44eb94 => {
  { cpu.sub32(cpu.r32(0x5c2484u32), 0x8000u32); }
  if cpu.zf { pc = 0x44ebbb; continue; }
  pc = 0x44eba0; continue;
 }
 0x44eba0 => {
  cpu.push(0x44eba5); f_0045c584(cpu);
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x44ebaf); f_0045c598(cpu);
  { cpu.sub32(cpu.r32(0x5c2484u32), 0x8000u32); }
  if !cpu.zf { cpu.poll(); pc = 0x44eba0; continue; }
  pc = 0x44ebbb; continue;
 }
 0x44ebbb => {
  cpu.push(0x44ebc0); f_0044eabc(cpu);
  cpu.push(0x44ebc5); f_0044eb20(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  cpu.push(0x44ebcc); f_004360a8(cpu);
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c2484u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x5c2488u32, v); }
  pc = 0x44ebde; continue;
 }
 0x44ebde => {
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
pub fn f_0044ebe8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44ebe8); }
 let mut pc: u32 = 0x44ebe8;
 loop { match pc {
 0x44ebe8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  pc = 0x44ebed; continue;
 }
 0x44ebed => {
  { let v: u32 = 0xbu32; cpu.eax = v; }
  cpu.push(0x44ebf7); f_0044ab74(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x44ec0c; continue; }
  pc = 0x44ebfb; continue;
 }
 0x44ebfb => {
  cpu.push(0x44ec00); f_0045c584(cpu);
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x44ec0a); f_0045c598(cpu);
  cpu.poll(); pc = 0x44ebed; continue;
 }
 0x44ec0c => {
  cpu.push(0x44ec11); f_0044eabc(cpu);
  cpu.push(0x44ec16); f_0044eb20(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  cpu.push(0x44ec1d); f_004360a8(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c2488u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x5c2484u32, v); }
  pc = 0x44ec29; continue;
 }
 0x44ec29 => {
  cpu.push(0x44ec2e); f_0045c584(cpu);
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x44ec38); f_0045c598(cpu);
  cpu.push(0x44ec3d); f_0044eb88(cpu);
  cpu.push(0x44ec42); f_0044e2e4(cpu);
  { let v: u32 = cpu.r32(0x5c24b4u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x44ec55; continue; }
  pc = 0x44ec4b; continue;
 }
 0x44ec4b => {
  { let v: u32 = 0x5c2494u32; cpu.eax = v; }
  cpu.push(0x44ec55); f_0044c790(cpu);
  pc = 0x44ec55; continue;
 }
 0x44ec55 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x5c25acu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x44ecb1; continue; }
  pc = 0x44ec65; continue;
 }
 0x44ec65 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x44ec67; continue;
 }
 0x44ec67 => {
  { let v: u32 = cpu.r32(0x5c24d0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x44eca9; continue; }
  pc = 0x44ec71; continue;
 }
 0x44ec71 => {
  { let v: u32 = 0x5c24bcu32.wrapping_add(cpu.ebx); cpu.eax = v; }
  cpu.push(0x44ec7c); f_0044c790(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x44ec87; continue; }
  pc = 0x44ec80; continue;
 }
 0x44ec80 => {
  { let v: u32 = cpu.r32(0x5c25acu32); cpu.eax = v; }
  pc = 0x44eca9; continue;
 }
 0x44ec87 => {
  { let v: u32 = 0x8u32; cpu.eax = v; }
  cpu.push(0x44ec91); f_0044cf90(cpu);
  { let v: u32 = cpu.r32(0x5c24d0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  cpu.push(0x44ec9c); f_004540fc(cpu);
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5c25acu32); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5c24d0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x44eca9; continue;
 }
 0x44eca9 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x18u32); cpu.ebx = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x44ec67; continue; }
  pc = 0x44ecb1; continue;
 }
 0x44ecb1 => {
  { cpu.sub32(cpu.r32(0x5c24b8u32), 0x1u32); }
  if cpu.zf { pc = 0x44ecbf; continue; }
  pc = 0x44ecba; continue;
 }
 0x44ecba => {
  cpu.push(0x44ecbf); f_0044e8e8(cpu);
  pc = 0x44ecbf; continue;
 }
 0x44ecbf => {
  { cpu.sub32(cpu.r32(0x5c25d0u32), 0x1u32); }
  if cpu.zf { pc = 0x44ecd5; continue; }
  pc = 0x44ecc8; continue;
 }
 0x44ecc8 => {
  { cpu.sub32(cpu.r32(0x5c2480u32), 0x1u32); }
  if !cpu.zf { cpu.poll(); pc = 0x44ec29; continue; }
  pc = 0x44ecd5; continue;
 }
 0x44ecd5 => {
  { let v: u32 = cpu.r32(0x5c25b8u32); cpu.eax = v; }
  cpu.push(0x44ecdf); f_00454178(cpu);
  { let v: u32 = cpu.r32(0x5c24b4u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x44eced; continue; }
  pc = 0x44ece8; continue;
 }
 0x44ece8 => {
  cpu.push(0x44eced); f_00454178(cpu);
  pc = 0x44eced; continue;
 }
 0x44eced => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x5c25acu32); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x44ed19; continue; }
  pc = 0x44ecfa; continue;
 }
 0x44ecfa => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x44ecfc; continue;
 }
 0x44ecfc => {
  { let v: u32 = cpu.r32(0x5c24d0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x44ed11; continue; }
  pc = 0x44ed06; continue;
 }
 0x44ed06 => {
  cpu.push(0x44ed0b); f_00454178(cpu);
  { let v: u32 = cpu.r32(0x5c25acu32); cpu.edx = v; }
  pc = 0x44ed11; continue;
 }
 0x44ed11 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x18u32); cpu.ebx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x44ecfc; continue; }
  pc = 0x44ed19; continue;
 }
 0x44ed19 => {
  { cpu.sub32(cpu.r32(0x5c25d0u32), 0x1u32); }
  if !cpu.zf { cpu.poll(); pc = 0x44ec29; continue; }
  pc = 0x44ed26; continue;
 }
 0x44ed26 => {
  cpu.push(0x44ed2b); f_0045c584(cpu);
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x44ed35); f_0045c598(cpu);
  cpu.push(0x44ed3a); f_0044eb88(cpu);
  { cpu.sub32(cpu.r32(0x5c25d0u32), 0x1u32); }
  if cpu.zf { cpu.poll(); pc = 0x44ed26; continue; }
  pc = 0x44ed43; continue;
 }
 0x44ed43 => {
  cpu.poll(); pc = 0x44ec29; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0044ed48(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44ed48); }
 let mut pc: u32 = 0x44ed48;
 loop { match pc {
 0x44ed48 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x5c24b4u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x44ed77; continue; }
  pc = 0x44ed58; continue;
 }
 0x44ed58 => {
  { let v: u32 = 0x8u32; cpu.eax = v; }
  cpu.push(0x44ed62); f_0044cf90(cpu);
  { let v: u32 = cpu.r32(0x5c24b4u32); cpu.edx = v; }
  cpu.push(0x44ed6d); f_004540fc(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x5c24b4u32, v); }
  pc = 0x44ed77; continue;
 }
 0x44ed77 => {
  { let v: u32 = cpu.r32(0x5c25b8u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x44ed9f; continue; }
  pc = 0x44ed80; continue;
 }
 0x44ed80 => {
  { let v: u32 = 0x8u32; cpu.eax = v; }
  cpu.push(0x44ed8a); f_0044cf90(cpu);
  { let v: u32 = cpu.r32(0x5c25b8u32); cpu.edx = v; }
  cpu.push(0x44ed95); f_004540fc(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x5c25b8u32, v); }
  pc = 0x44ed9f; continue;
 }
 0x44ed9f => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5c25d0u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x5c24b0u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x5c2488u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x5c2484u32, v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x5c25acu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x44ee00; continue; }
  pc = 0x44edca; continue;
 }
 0x44edca => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x44edce; continue;
 }
 0x44edce => {
  { let v: u32 = cpu.r32(0x5c24d0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x44edf8; continue; }
  pc = 0x44edd8; continue;
 }
 0x44edd8 => {
  { let v: u32 = 0x8u32; cpu.eax = v; }
  cpu.push(0x44ede2); f_0044cf90(cpu);
  { let v: u32 = cpu.r32(0x5c24d0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  cpu.push(0x44eded); f_004540fc(cpu);
  { let v: u32 = cpu.edi; cpu.w32(0x5c24d0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x5c25acu32); cpu.eax = v; }
  pc = 0x44edf8; continue;
 }
 0x44edf8 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x18u32); cpu.ebx = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x44edce; continue; }
  pc = 0x44ee00; continue;
 }
 0x44ee00 => {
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
pub fn f_0044ee0c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44ee0c); }
 let mut pc: u32 = 0x44ee0c;
 loop { match pc {
 0x44ee0c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0x8000u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c2484u32, v); }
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
pub fn f_0044ee24(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44ee24); }
 let mut pc: u32 = 0x44ee24;
 loop { match pc {
 0x44ee24 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0xffffff10u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x5c24b4u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x5c25b8u32, v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x44ee3c; continue;
 }
 0x44ee3c => {
  { let v: u32 = cpu.edx; cpu.w32(0x5c25c0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.add32(cpu.eax, 0x18u32); cpu.eax = v; }
  if !cpu.zf { cpu.poll(); pc = 0x44ee3c; continue; }
  pc = 0x44ee47; continue;
 }
 0x44ee47 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0xbu32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x5c24b8u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x5c24b0u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x5c25d0u32, v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x44ee67); f_0044aae0(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c2488u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x5c2484u32, v); }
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
pub fn f_0044ee7c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44ee7c); }
 let mut pc: u32 = 0x44ee7c;
 loop { match pc {
 0x44ee7c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  cpu.push(0x44ee84); f_0044e794(cpu);
  { let v: u32 = 0xeu32; cpu.eax = v; }
  cpu.push(0x44ee8e); f_0045e708(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x44ee9b; continue; }
  pc = 0x44ee92; continue;
 }
 0x44ee92 => {
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x44ee9b => {
  { let v: u32 = 0x1u32; cpu.w32(0x5c2480u32, v); }
  cpu.poll(); pc = 0x44ee92; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0044eea8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44eea8); }
 let mut pc: u32 = 0x44eea8;
 loop { match pc {
 0x44eea8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  cpu.push(0x44eeb2); f_004360a8(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c2480u32, v); }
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
pub fn f_0044eec4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44eec4); }
 let mut pc: u32 = 0x44eec4;
 loop { match pc {
 0x44eec4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0xbu32; cpu.eax = v; }
  cpu.push(0x44eed1); f_0044ab74(cpu);
  cpu.push(0x44eed6); f_00440f70(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c25acu32, v); }
  { cpu.sub32(cpu.eax, 0xau32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x44eef3; continue; }
  pc = 0x44eee4; continue;
 }
 0x44eee4 => {
  { let v: u32 = 0x47cb03u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x44eef3); f_0043e9ec(cpu);
  pc = 0x44eef3; continue;
 }
 0x44eef3 => {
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
pub fn f_0044ef00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44ef00); }
 let mut pc: u32 = 0x44ef00;
 loop { match pc {
 0x44ef00 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x5c2608u32); cpu.eax = v; }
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
pub fn f_0044ef14(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44ef14); }
 let mut pc: u32 = 0x44ef14;
 loop { match pc {
 0x44ef14 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  cpu.push(0x44ef1c); f_00445eb8(cpu);
  cpu.push(0x44ef21); f_0043e588(cpu);
  cpu.push(0x44ef26); f_0043fcbc(cpu);
  cpu.push(0x44ef2b); f_0043e8dc(cpu);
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
pub fn f_0044ef34(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44ef34); }
 let mut pc: u32 = 0x44ef34;
 loop { match pc {
 0x44ef34 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  cpu.push(0x44ef3c); f_00454ac0(cpu);
  cpu.push(0x44ef41); f_0045c0a0(cpu);
  cpu.push(0x44ef46); f_0043e574(cpu);
  cpu.push(0x44ef4b); f_0043fc80(cpu);
  cpu.push(0x44ef50); f_00445e9c(cpu);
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
pub fn f_0044ef5c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44ef5c); }
 let mut pc: u32 = 0x44ef5c;
 loop { match pc {
 0x44ef5c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff0u32); cpu.esp = v; }
  { let v: u32 = 0xffffffffu32; cpu.ebx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  cpu.push(0x44ef8c); f_004556b8(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  cpu.push(0x44ef93); f_0045c584(cpu);
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x44ef9c); f_004588a0(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x44efa5); f_004579b8(cpu);
  cpu.push(0x44efaa); f_0045c584(cpu);
  cpu.push(0x44efaf); f_0045c3cc(cpu);
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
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
pub fn f_0044efbc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44efbc); }
 let mut pc: u32 = 0x44efbc;
 loop { match pc {
 0x44efbc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x44efc6); f_0045c584(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x44efd0); f_0045572c(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x44efdb); f_004588a0(cpu);
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x44efe7); f_004579b8(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x44efee); f_0045c3cc(cpu);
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
pub fn f_0044effc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44effc); }
 let mut pc: u32 = 0x44effc;
 loop { match pc {
 0x44effc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xc0u32; cpu.eax = v; }
  { let v: u32 = 0x4u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x44efbcu32; cpu.edx = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x44f023); f_0045c310(cpu);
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
pub fn f_0044f02c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44f02c); }
 let mut pc: u32 = 0x44f02c;
 loop { match pc {
 0x44f02c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x44f03b); f_0045af48(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x33340031u32; cpu.edx = v; }
  cpu.push(0x44f047); f_0045d950(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x44f215; continue; }
  pc = 0x44f051; continue;
 }
 0x44f051 => {
  { let v: u32 = 0x5c25e4u32; cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = 0x24u32; cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x44f06c; continue; }
  pc = 0x44f06a; continue;
 }
 0x44f06a => {
  { cpu.movs(1, true); }
  pc = 0x44f06c; continue;
 }
 0x44f06c => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x5c25e4u32), 0x24u32); }
  if cpu.zf { pc = 0x44f0be; continue; }
  pc = 0x44f076; continue;
 }
 0x44f076 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47cbaau32; cpu.edx = v; }
  { let v = 0xd9u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47cb8fu32; cpu.push(v); }
  cpu.push(0x44f08e); f_00442884(cpu);
  { let v: u32 = 0x47cbaau32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0xd9u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47cbbcu32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x44f0ac); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x44f0be); f_0043e9ec(cpu);
  pc = 0x44f0be; continue;
 }
 0x44f0be => {
  { cpu.sub32(cpu.r32(0x5c25e8u32), 0x1000u32); }
  if cpu.zf { pc = 0x44f112; continue; }
  pc = 0x44f0ca; continue;
 }
 0x44f0ca => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47cbaau32; cpu.edx = v; }
  { let v = 0xdau32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47cb8fu32; cpu.push(v); }
  cpu.push(0x44f0e2); f_00442884(cpu);
  { let v: u32 = 0x47cbaau32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0xdau32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47cbbcu32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x44f100); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x44f112); f_0043e9ec(cpu);
  pc = 0x44f112; continue;
 }
 0x44f112 => {
  { let v: u32 = cpu.r32(0x5c25ecu32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x44f163; continue; }
  pc = 0x44f11b; continue;
 }
 0x44f11b => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47cbaau32; cpu.edx = v; }
  { let v = 0xdbu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47cb8fu32; cpu.push(v); }
  cpu.push(0x44f133); f_00442884(cpu);
  { let v: u32 = 0x47cbaau32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0xdbu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47cbbcu32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x44f151); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x44f163); f_0043e9ec(cpu);
  pc = 0x44f163; continue;
 }
 0x44f163 => {
  { let v: u32 = cpu.r32(0x5c25f0u32); cpu.eax = v; }
  cpu.push(0x44f16d); f_0044c42c(cpu);
  { let v: u32 = cpu.r32(0x5c25f4u32); cpu.eax = v; }
  cpu.push(0x44f177); f_004557b4(cpu);
  { let v: u32 = 0x2000000u32; cpu.eax = v; }
  { let v: u32 = 0x33340013u32; cpu.edx = v; }
  cpu.push(0x44f186); f_0045d950(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x44f1fb; continue; }
  pc = 0x44f190; continue;
 }
 0x44f190 => {
  { let v: u32 = cpu.r32(0x5c2604u32); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  cpu.push(0x44f19d); f_00433158(cpu);
  { let v: u32 = cpu.r32(0x5c25f8u32); cpu.eax = v; }
  cpu.push(0x44f1a7); f_0042cc70(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x3334000eu32; cpu.edx = v; }
  cpu.push(0x44f1b3); f_0045d950(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x5c25fcu32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x44f1c2; continue; }
  pc = 0x44f1be; continue;
 }
 0x44f1be => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x44f1df; continue; }
  pc = 0x44f1c2; continue;
 }
 0x44f1c2 => {
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  cpu.push(0x44f1c9); f_0045ad94(cpu);
  { let v: u32 = cpu.r32(0x5c2600u32); cpu.eax = v; }
  cpu.push(0x44f1d3); f_00441590(cpu);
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
 0x44f1df => {
  { let v: u32 = 0x47cbecu32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x44f1f1); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x5c25fcu32); cpu.eax = v; }
  cpu.poll(); pc = 0x44f1c2; continue;
 }
 0x44f1fb => {
  { let v: u32 = 0x47cbd3u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x44f20d); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  cpu.poll(); pc = 0x44f190; continue;
 }
 0x44f215 => {
  { let v: u32 = 0x47cb20u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x44f227); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  cpu.poll(); pc = 0x44f051; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0044f230(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44f230); }
 let mut pc: u32 = 0x44f230;
 loop { match pc {
 0x44f230 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x44ef5cu32; cpu.edx = v; }
  { let v: u32 = 0xc0u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x44f24e); f_0045c310(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x44ebe8u32; cpu.edx = v; }
  { let v: u32 = 0x60u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x44f269); f_0045c310(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x4370b0u32; cpu.edx = v; }
  { let v: u32 = 0x80u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x44f284); f_0045c310(cpu);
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
pub fn f_0044f290(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44f290); }
 let mut pc: u32 = 0x44f290;
 loop { match pc {
 0x44f290 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x44f29c); f_004364a4(cpu);
  cpu.push(0x44f2a1); f_0045efb0(cpu);
  cpu.push(0x44f2a6); f_0044d7d4(cpu);
  cpu.push(0x44f2ab); f_0045bc74(cpu);
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.push(0x44f2b5); f_0045dab0(cpu);
  cpu.push(0x44f2ba); f_0044ee24(cpu);
  cpu.push(0x44f2bf); f_00453df4(cpu);
  cpu.push(0x44f2c4); f_0045fdf0(cpu);
  cpu.push(0x44f2c9); f_0045e834(cpu);
  cpu.push(0x44f2ce); f_00432e90(cpu);
  cpu.push(0x44f2d3); f_0044ef14(cpu);
  cpu.push(0x44f2d8); f_0044ef34(cpu);
  cpu.push(0x44f2dd); f_0044f02c(cpu);
  cpu.push(0x44f2e2); f_0044f230(cpu);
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
pub fn f_0044f2f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44f2f0); }
 let mut pc: u32 = 0x44f2f0;
 loop { match pc {
 0x44f2f0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x44f2fd); f_0045c584(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  cpu.push(0x44f30a); f_00452910(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x5u32; cpu.edx = v; }
  cpu.push(0x44f328); f_0045a020(cpu);
  pc = 0x44f328; continue;
 }
 0x44f328 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x44f334); f_0045c598(cpu);
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x44f342); f_00449cdc(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x2u32; cpu.ecx = v; }
  cpu.push(0x44f352); f_0045a39c(cpu);
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.zf { cpu.poll(); pc = 0x44f328; continue; }
  pc = 0x44f359; continue;
 }
 0x44f359 => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x44f361); f_00452910(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x6u32; cpu.edx = v; }
  cpu.push(0x44f37f); f_0045a020(cpu);
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x44f389); f_00452c3c(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x44f390); f_0045c3cc(cpu);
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
pub fn f_0044f39c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44f39c); }
 let mut pc: u32 = 0x44f39c;
 loop { match pc {
 0x44f39c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  cpu.push(0x44f3b3); f_00452c88(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x44f400; continue; }
  pc = 0x44f3b7; continue;
 }
 0x44f3b7 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = 0x2u32; cpu.ecx = v; }
  cpu.push(0x44f3c5); f_0045a39c(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if cpu.zf { pc = 0x44f400; continue; }
  pc = 0x44f3cc; continue;
 }
 0x44f3cc => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x44f3d8); f_00452c3c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x44f2f0u32; cpu.edx = v; }
  { let v: u32 = 0xcu32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x80b0u32; cpu.eax = v; }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x44f400); f_0045c310(cpu);
  pc = 0x44f400; continue;
 }
 0x44f400 => {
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
pub fn f_0044f40c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44f40c); }
 let mut pc: u32 = 0x44f40c;
 loop { match pc {
 0x44f40c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  pc = 0x44f414; continue;
 }
 0x44f414 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x44f416; continue;
 }
 0x44f416 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x44f41d); f_00452880(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x44f443; continue; }
  pc = 0x44f423; continue;
 }
 0x44f423 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x44f430); f_00449cdc(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x44f443); f_0044f39c(cpu);
  pc = 0x44f443; continue;
 }
 0x44f443 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x2u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x44f416; continue; }
  pc = 0x44f449; continue;
 }
 0x44f449 => {
  cpu.push(0x44f44e); f_0045c584(cpu);
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x44f458); f_0045c598(cpu);
  cpu.poll(); pc = 0x44f414; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0044f460(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44f460); }
 let mut pc: u32 = 0x44f460;
 loop { match pc {
 0x44f460 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c2630u32, v); }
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
pub fn f_0044f474(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44f474); }
 let mut pc: u32 = 0x44f474;
 loop { match pc {
 0x44f474 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x44f481); f_0045c584(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  cpu.push(0x44f48b); f_0045572c(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebx)), 0xcu32); }
  { let v: u8 = (cpu.zf) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x44f4a2); f_004588a0(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x44f4ae); f_004579b8(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x44f4c7; continue; }
  pc = 0x44f4b5; continue;
 }
 0x44f4b5 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x44f4bc); f_0045c3cc(cpu);
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x44f4c7 => {
  cpu.push(0x44f4cc); f_0044e1bc(cpu);
  cpu.poll(); pc = 0x44f4b5; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0044f4d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44f4d0); }
 let mut pc: u32 = 0x44f4d0;
 loop { match pc {
 0x44f4d0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x80b0u32; cpu.eax = v; }
  { let v: u32 = 0x4u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x44f474u32; cpu.edx = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x44f4f7); f_0045c310(cpu);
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
pub fn f_0044f500(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44f500); }
 let mut pc: u32 = 0x44f500;
 loop { match pc {
 0x44f500 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x44f50c); f_0045c584(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = 0xfffffffeu32; cpu.eax = v; }
  cpu.push(0x44f518); f_00453dac(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x44f521); f_00449e20(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x44f59a; continue; }
  pc = 0x44f529; continue;
 }
 0x44f529 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x44f530); f_004528e0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x44f59a; continue; }
  pc = 0x44f538; continue;
 }
 0x44f538 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x44f53f); f_004529a0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x44f59a; continue; }
  pc = 0x44f547; continue;
 }
 0x44f547 => {
  { cpu.sub32(cpu.r32(0x7cu32.wrapping_add(cpu.ebx)), 0xffffffffu32); }
  if cpu.zf { pc = 0x44f5ad; continue; }
  pc = 0x44f551; continue;
 }
 0x44f551 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x44f56e); f_0045396c(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  cpu.push(0x44f575); f_0045ca80(cpu);
  pc = 0x44f575; continue;
 }
 0x44f575 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x44f57c); f_00452be0(cpu);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x44f59a; continue; }
  pc = 0x44f581; continue;
 }
 0x44f581 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x44f588); f_00452c08(cpu);
  { cpu.sub32(cpu.esi, cpu.eax); }
  if !cpu.zf { pc = 0x44f59a; continue; }
  pc = 0x44f58c; continue;
 }
 0x44f58c => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x44f598); f_0045c598(cpu);
  cpu.poll(); pc = 0x44f575; continue;
 }
 0x44f59a => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  cpu.push(0x44f5a1); f_0045c3cc(cpu);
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
 0x44f5ad => {
  { let v: u32 = 0x47cc88u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x44f5bc); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x44f551; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0044f5c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44f5c0); }
 let mut pc: u32 = 0x44f5c0;
 loop { match pc {
 0x44f5c0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = 0x8u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x80b0u32; cpu.eax = v; }
  { let v: u32 = 0x44f500u32; cpu.edx = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x44f5ee); f_0045c310(cpu);
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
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
pub fn f_0044f5f8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44f5f8); }
 let mut pc: u32 = 0x44f5f8;
 loop { match pc {
 0x44f5f8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x5c2630u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x5c2630u32, v); }
  { cpu.sub32(cpu.ecx, 0x1u32); }
  if !cpu.zf { pc = 0x44f6e0; continue; }
  pc = 0x44f617; continue;
 }
 0x44f617 => {
  cpu.push(0x44f61c); f_0045e8b0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x44f6bd; continue; }
  pc = 0x44f624; continue;
 }
 0x44f624 => {
  cpu.push(0x44f629); f_0045e8e8(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x44f69d; continue; }
  pc = 0x44f632; continue;
 }
 0x44f632 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = 0x5u32; cpu.ecx = v; }
  cpu.push(0x44f641); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x44f679; continue; }
  pc = 0x44f646; continue;
 }
 0x44f646 => {
  { cpu.sub32(cpu.ebx, 0x13u32); }
  if cpu.zf { pc = 0x44f665; continue; }
  pc = 0x44f64b; continue;
 }
 0x44f64b => {
  { cpu.sub32(cpu.ebx, 0x9u32); }
  if cpu.zf { pc = 0x44f665; continue; }
  pc = 0x44f650; continue;
 }
 0x44f650 => {
  { cpu.sub32(cpu.ebx, 0xau32); }
  if !cpu.zf { pc = 0x44f6d5; continue; }
  pc = 0x44f659; continue;
 }
 0x44f659 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  cpu.push(0x44f660); f_00460dc0(cpu);
  pc = 0x44f6d5; continue;
 }
 0x44f665 => {
  cpu.push(0x44f66a); f_0043f8d0(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  cpu.push(0x44f674); f_0044f5c0(cpu);
  pc = 0x44f6d5; continue;
 }
 0x44f679 => {
  { cpu.sub32(cpu.ebx, 0x13u32); }
  if cpu.zf { pc = 0x44f6d5; continue; }
  pc = 0x44f682; continue;
 }
 0x44f682 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x44f69b); f_0045a020(cpu);
  pc = 0x44f6d5; continue;
 }
 0x44f69d => {
  { cpu.sub32(cpu.ebx, 0x13u32); }
  if cpu.zf { pc = 0x44f6d5; continue; }
  pc = 0x44f6a2; continue;
 }
 0x44f6a2 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x44f6bb); f_0045a020(cpu);
  pc = 0x44f6d5; continue;
 }
 0x44f6bd => {
  { cpu.sub32(cpu.ebx, 0x13u32); }
  if cpu.zf { pc = 0x44f6d5; continue; }
  pc = 0x44f6c2; continue;
 }
 0x44f6c2 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x44f6d5); f_0045f024(cpu);
  pc = 0x44f6d5; continue;
 }
 0x44f6d5 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x44f6e0 => {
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
pub fn f_0044f6ec(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44f6ec); }
 let mut pc: u32 = 0x44f6ec;
 loop { match pc {
 0x44f6ec => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x5c9078u32); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  if cpu.zf { pc = 0x44f708; continue; }
  pc = 0x44f703; continue;
 }
 0x44f703 => {
  { cpu.sub32(cpu.ebx, 0x5u32); }
  if cpu.zf { pc = 0x44f71a; continue; }
  pc = 0x44f708; continue;
 }
 0x44f708 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x5c262cu32)); cpu.w32(0x5c262cu32, v); }
  cpu.push(0x44f713); f_0044ef00(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x5c2628u32, v); }
  pc = 0x44f71f; continue;
 }
 0x44f71a => {
  cpu.push(0x44f71f); f_0044e1bc(cpu);
  pc = 0x44f71f; continue;
 }
 0x44f71f => {
  { cpu.sub32(cpu.ebx, 0x4u32); }
  if cpu.zf { pc = 0x44f73f; continue; }
  pc = 0x44f724; continue;
 }
 0x44f724 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x44f737; continue; }
  pc = 0x44f728; continue;
 }
 0x44f728 => {
  { cpu.sub32(cpu.ebx, 0x1u32); }
  if cpu.zf { pc = 0x44f737; continue; }
  pc = 0x44f72d; continue;
 }
 0x44f72d => {
  { cpu.sub32(cpu.ebx, 0x2u32); }
  if cpu.zf { pc = 0x44f737; continue; }
  pc = 0x44f732; continue;
 }
 0x44f732 => {
  { cpu.sub32(cpu.ebx, 0x3u32); }
  if !cpu.zf { pc = 0x44f75c; continue; }
  pc = 0x44f737; continue;
 }
 0x44f737 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x5c2624u32)); cpu.w32(0x5c2624u32, v); }
  pc = 0x44f75c; continue;
 }
 0x44f73f => {
  { let v: u32 = cpu.r32(0x47cc20u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x47cc20u32, v); }
  if !cpu.zf { pc = 0x44f756; continue; }
  pc = 0x44f74c; continue;
 }
 0x44f74c => {
  { let v: u32 = 0x1u32; cpu.w32(0x47cc20u32, v); }
  pc = 0x44f756; continue;
 }
 0x44f756 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x5c2624u32)); cpu.w32(0x5c2624u32, v); }
  pc = 0x44f75c; continue;
 }
 0x44f75c => {
  cpu.push(0x44f761); f_0044e240(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x44f76e; continue; }
  pc = 0x44f765; continue;
 }
 0x44f765 => {
  { cpu.sub32(cpu.ebx, 0xcu32); }
  if !cpu.zf { pc = 0x44f8ff; continue; }
  pc = 0x44f76e; continue;
 }
 0x44f76e => {
  { cpu.sub32(cpu.ebx, 0x5u32); }
  if cpu.zf { pc = 0x44f782; continue; }
  pc = 0x44f773; continue;
 }
 0x44f773 => {
  { cpu.sub32(cpu.ebx, 0x10u32); }
  if cpu.zf { pc = 0x44f782; continue; }
  pc = 0x44f778; continue;
 }
 0x44f778 => {
  { cpu.sub32(cpu.ebx, 0x11u32); }
  if cpu.zf { pc = 0x44f782; continue; }
  pc = 0x44f77d; continue;
 }
 0x44f77d => {
  { cpu.sub32(cpu.ebx, 0x12u32); }
  if !cpu.zf { pc = 0x44f7ba; continue; }
  pc = 0x44f782; continue;
 }
 0x44f782 => {
  cpu.push(0x44f787); f_004324dc(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x44f7b5; continue; }
  pc = 0x44f78b; continue;
 }
 0x44f78b => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  cpu.push(0x44f792); f_00436108(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x44f7ba; continue; }
  pc = 0x44f796; continue;
 }
 0x44f796 => {
  cpu.push(0x44f79b); f_00436140(cpu);
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x4u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x44f7ba; continue; }
  pc = 0x44f7a3; continue;
 }
 0x44f7a3 => {
  { let v: u32 = cpu.r32(0x47cc20u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  cpu.poll(); pc = cpu.eax; continue;
 }
 0x44f7b5 => {
  cpu.push(0x44f7ba); f_00432400(cpu);
  pc = 0x44f7ba; continue;
 }
 0x44f7ba => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.push(0x44f7c4); f_00436108(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x44f8eb; continue; }
  pc = 0x44f7cc; continue;
 }
 0x44f7cc => {
  { cpu.sub32(cpu.ebx, 0x13u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x44f909; continue; }
  pc = 0x44f7d5; continue;
 }
 0x44f7d5 => {
  { let v: u32 = cpu.r32(0x47cc38u32.wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.ebx = v; }
  cpu.poll(); pc = cpu.ebx; continue;
 }
 0x44f8eb => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x44f8f5); f_0043442c(cpu);
  pc = 0x44f8f5; continue;
 }
 0x44f8f5 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x44f8ff => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x44f909 => {
  { let v: u32 = 0x47cca4u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x44f918); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x44f8f5; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0044f7ac(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44f7ac); }
 let mut pc: u32 = 0x44f7ac;
 loop { match pc {
 0x44f7ac => {
  pc = 0x44f7ba; continue;
 }
 0x44f7ba => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.push(0x44f7c4); f_00436108(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x44f8eb; continue; }
  pc = 0x44f7cc; continue;
 }
 0x44f7cc => {
  { cpu.sub32(cpu.ebx, 0x13u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x44f909; continue; }
  pc = 0x44f7d5; continue;
 }
 0x44f7d5 => {
  { let v: u32 = cpu.r32(0x47cc38u32.wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.ebx = v; }
  cpu.poll(); pc = cpu.ebx; continue;
 }
 0x44f8eb => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x44f8f5); f_0043442c(cpu);
  pc = 0x44f8f5; continue;
 }
 0x44f8f5 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x44f909 => {
  { let v: u32 = 0x47cca4u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x44f918); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x44f8f5; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0044f7ae(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44f7ae); }
 let mut pc: u32 = 0x44f7ae;
 loop { match pc {
 0x44f7ae => {
  cpu.push(0x44f7b3); f_00436efc(cpu);
  pc = 0x44f7ba; continue;
 }
 0x44f7ba => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.push(0x44f7c4); f_00436108(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x44f8eb; continue; }
  pc = 0x44f7cc; continue;
 }
 0x44f7cc => {
  { cpu.sub32(cpu.ebx, 0x13u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x44f909; continue; }
  pc = 0x44f7d5; continue;
 }
 0x44f7d5 => {
  { let v: u32 = cpu.r32(0x47cc38u32.wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.ebx = v; }
  cpu.poll(); pc = cpu.ebx; continue;
 }
 0x44f8eb => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x44f8f5); f_0043442c(cpu);
  pc = 0x44f8f5; continue;
 }
 0x44f8f5 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x44f909 => {
  { let v: u32 = 0x47cca4u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x44f918); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x44f8f5; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0044f7de(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44f7de); }
 let mut pc: u32 = 0x44f7de;
 loop { match pc {
 0x44f7de => {
  { let v: u32 = 0x770u32; cpu.eax = v; }
  cpu.push(0x44f7e8); f_00463334(cpu);
  pc = 0x44f8f5; continue;
 }
 0x44f8f5 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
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
pub fn f_0044f7ed(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44f7ed); }
 let mut pc: u32 = 0x44f7ed;
 loop { match pc {
 0x44f7ed => {
  cpu.push(0x44f7f2); f_0044eea8(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  cpu.push(0x44f7f9); f_004321e8(cpu);
  pc = 0x44f8f5; continue;
 }
 0x44f8f5 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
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
pub fn f_0044f7fe(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44f7fe); }
 let mut pc: u32 = 0x44f7fe;
 loop { match pc {
 0x44f7fe => {
  cpu.push(0x44f803); f_0044eea8(cpu);
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.push(0x44f80d); f_00436e38(cpu);
  pc = 0x44f8f5; continue;
 }
 0x44f8f5 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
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
pub fn f_0044f812(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44f812); }
 let mut pc: u32 = 0x44f812;
 loop { match pc {
 0x44f812 => {
  cpu.push(0x44f817); f_0044eea8(cpu);
  { let v: u32 = 0x7u32; cpu.eax = v; }
  cpu.push(0x44f821); f_0043d368(cpu);
  pc = 0x44f8f5; continue;
 }
 0x44f8f5 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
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
pub fn f_0044f826(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44f826); }
 let mut pc: u32 = 0x44f826;
 loop { match pc {
 0x44f826 => {
  cpu.push(0x44f82b); f_0044eea8(cpu);
  { let v: u32 = 0x3u32; cpu.eax = v; }
  cpu.push(0x44f835); f_0043d368(cpu);
  pc = 0x44f8f5; continue;
 }
 0x44f8f5 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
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
pub fn f_0044f83a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44f83a); }
 let mut pc: u32 = 0x44f83a;
 loop { match pc {
 0x44f83a => {
  cpu.push(0x44f83f); f_0044eea8(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  cpu.push(0x44f846); f_0043d368(cpu);
  pc = 0x44f8f5; continue;
 }
 0x44f8f5 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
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
pub fn f_0044f84b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44f84b); }
 let mut pc: u32 = 0x44f84b;
 loop { match pc {
 0x44f84b => {
  pc = 0x44f8f5; continue;
 }
 0x44f8f5 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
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
pub fn f_0044f850(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44f850); }
 let mut pc: u32 = 0x44f850;
 loop { match pc {
 0x44f850 => {
  { let v: u32 = cpu.r32(0x5c2620u32); cpu.ebx = v; }
  cpu.push(0x44f85b); f_0044ef00(cpu);
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebx); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x4u32); }
  if (cpu.cf || cpu.zf) { pc = 0x44f8f5; continue; }
  pc = 0x44f866; continue;
 }
 0x44f866 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0xbu32; cpu.eax = v; }
  cpu.push(0x44f873); f_0044f5f8(cpu);
  cpu.push(0x44f878); f_0044ef00(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x5c2620u32, v); }
  pc = 0x44f8f5; continue;
 }
 0x44f8f5 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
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
pub fn f_0044f882(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44f882); }
 let mut pc: u32 = 0x44f882;
 loop { match pc {
 0x44f882 => {
  { let v: u32 = cpu.r32(0x5c2620u32); cpu.ebx = v; }
  cpu.push(0x44f88d); f_0044ef00(cpu);
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebx); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x4u32); }
  if (cpu.cf || cpu.zf) { pc = 0x44f8f5; continue; }
  pc = 0x44f898; continue;
 }
 0x44f898 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0xau32; cpu.eax = v; }
  cpu.push(0x44f8a5); f_0044f5f8(cpu);
  cpu.push(0x44f8aa); f_0044ef00(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x5c2620u32, v); }
  pc = 0x44f8f5; continue;
 }
 0x44f8f5 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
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
pub fn f_0044f8b1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44f8b1); }
 let mut pc: u32 = 0x44f8b1;
 loop { match pc {
 0x44f8b1 => {
  { let v: u32 = cpu.r32(0x5c2620u32); cpu.ebx = v; }
  cpu.push(0x44f8bc); f_0044ef00(cpu);
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebx); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x4u32); }
  if (cpu.cf || cpu.zf) { pc = 0x44f8f5; continue; }
  pc = 0x44f8c3; continue;
 }
 0x44f8c3 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x9u32; cpu.eax = v; }
  cpu.push(0x44f8d0); f_0044f5f8(cpu);
  cpu.push(0x44f8d5); f_0044ef00(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x5c2620u32, v); }
  pc = 0x44f8f5; continue;
 }
 0x44f8f5 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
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
pub fn f_0044f8dc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44f8dc); }
 let mut pc: u32 = 0x44f8dc;
 loop { match pc {
 0x44f8dc => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x13u32; cpu.eax = v; }
  cpu.push(0x44f8e9); f_0044f5f8(cpu);
  pc = 0x44f8f5; continue;
 }
 0x44f8f5 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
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
pub fn f_0044f91c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44f91c); }
 let mut pc: u32 = 0x44f91c;
 loop { match pc {
 0x44f91c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x47cc20u32); cpu.eax = v; }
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
pub fn f_0044f930(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44f930); }
 let mut pc: u32 = 0x44f930;
 loop { match pc {
 0x44f930 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x5c2624u32); cpu.eax = v; }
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
pub fn f_0044f944(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44f944); }
 let mut pc: u32 = 0x44f944;
 loop { match pc {
 0x44f944 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x5c2624u32); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if cpu.zf { pc = 0x44f964; continue; }
  pc = 0x44f951; continue;
 }
 0x44f951 => {
  cpu.push(0x44f956); f_0043f8d0(cpu);
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x44f964 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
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
pub fn f_0044f970(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44f970); }
 let mut pc: u32 = 0x44f970;
 loop { match pc {
 0x44f970 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x5c262cu32); cpu.eax = v; }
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
pub fn f_0044f984(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44f984); }
 let mut pc: u32 = 0x44f984;
 loop { match pc {
 0x44f984 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x5c2628u32); cpu.ebx = v; }
  cpu.push(0x44f994); f_0044ef00(cpu);
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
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
pub fn f_0044f9a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44f9a0); }
 let mut pc: u32 = 0x44f9a0;
 loop { match pc {
 0x44f9a0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  cpu.push(0x44f9a8); f_0044ef00(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x5c2628u32, v); }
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
pub fn f_0044f9c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44f9c0); }
 let mut pc: u32 = 0x44f9c0;
 loop { match pc {
 0x44f9c0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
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
pub fn f_0044f9cc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44f9cc); }
 let mut pc: u32 = 0x44f9cc;
 loop { match pc {
 0x44f9cc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = 0x47ccc0u32; cpu.eax = v; }
  cpu.push(0x44f9db); f_0044f9c0(cpu);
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
pub fn f_0044f9e4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44f9e4); }
 let mut pc: u32 = 0x44f9e4;
 loop { match pc {
 0x44f9e4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = 0x47ccecu32; cpu.eax = v; }
  cpu.push(0x44f9f3); f_0044f9c0(cpu);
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
pub fn f_0044f9fc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44f9fc); }
 let mut pc: u32 = 0x44f9fc;
 loop { match pc {
 0x44f9fc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = 0x47cd08u32; cpu.eax = v; }
  cpu.push(0x44fa0b); f_0044f9c0(cpu);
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
pub fn f_0044fa14(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44fa14); }
 let mut pc: u32 = 0x44fa14;
 loop { match pc {
 0x44fa14 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = 0x47cd38u32; cpu.eax = v; }
  cpu.push(0x44fa23); f_0044f9c0(cpu);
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
pub fn f_0044fa30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44fa30); }
 let mut pc: u32 = 0x44fa30;
 loop { match pc {
 0x44fa30 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x5c265cu32); cpu.eax = v; }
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
pub fn f_0044fa44(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44fa44); }
 let mut pc: u32 = 0x44fa44;
 loop { match pc {
 0x44fa44 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x5c2658u32); cpu.eax = v; }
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
pub fn f_0044fa58(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44fa58); }
 let mut pc: u32 = 0x44fa58;
 loop { match pc {
 0x44fa58 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c265cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x5c2654u32, v); }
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
pub fn f_0044fa70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44fa70); }
 let mut pc: u32 = 0x44fa70;
 loop { match pc {
 0x44fa70 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c2658u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x5c2650u32, v); }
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
pub fn f_0044fa88(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44fa88); }
 let mut pc: u32 = 0x44fa88;
 loop { match pc {
 0x44fa88 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c265cu32, v); }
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
pub fn f_0044fa9c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44fa9c); }
 let mut pc: u32 = 0x44fa9c;
 loop { match pc {
 0x44fa9c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c2658u32, v); }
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
pub fn f_0044fab0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44fab0); }
 let mut pc: u32 = 0x44fab0;
 loop { match pc {
 0x44fab0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x5c2654u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c2650u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c265cu32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x5c2658u32, v); }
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
pub fn f_0044fb60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44fb60); }
 let mut pc: u32 = 0x44fb60;
 loop { match pc {
 0x44fb60 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x20u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.ecx, 0x0u32); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf != cpu.of) { pc = 0x44fc31; continue; }
  pc = 0x44fb84; continue;
 }
 0x44fb84 => {
  { cpu.sub32(cpu.ecx, 0x9u32); }
  if (cpu.sf == cpu.of) { pc = 0x44fc31; continue; }
  pc = 0x44fb8d; continue;
 }
 0x44fb8d => {
  { let v: u32 = cpu.ecx.wrapping_add(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x47cdd4u32.wrapping_add(cpu.ecx.wrapping_mul(8))); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x44fb9b; continue;
 }
 0x44fb9b => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x44fb9b; continue; }
  pc = 0x44fba5; continue;
 }
 0x44fba5 => {
  { cpu.sub32(cpu.ebx, 0x3u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x44fbd2; continue; }
  pc = 0x44fbaa; continue;
 }
 0x44fbaa => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x44fc1d; continue; }
  pc = 0x44fbb2; continue;
 }
 0x44fbb2 => {
  { cpu.sub32(cpu.ebx, 0x1u32); }
  if cpu.zf { pc = 0x44fc09; continue; }
  pc = 0x44fbbb; continue;
 }
 0x44fbbb => {
  { cpu.sub32(cpu.ebx, 0x2u32); }
  if cpu.zf { pc = 0x44fbf5; continue; }
  pc = 0x44fbc0; continue;
 }
 0x44fbc0 => {
  { let v: u32 = 0x47cee5u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x44fbcf); f_00464975(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x44fbd2; continue;
 }
 0x44fbd2 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x44fbe6); f_00464951(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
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
 0x44fbf5 => {
  { let v: u32 = 0x47cee0u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x44fc04); f_00464975(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  cpu.poll(); pc = 0x44fbd2; continue;
 }
 0x44fc09 => {
  { let v: u32 = 0x47cedbu32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x44fc18); f_00464975(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  cpu.poll(); pc = 0x44fbd2; continue;
 }
 0x44fc1d => {
  { let v: u32 = 0x47ced6u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x44fc2c); f_00464975(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  cpu.poll(); pc = 0x44fbd2; continue;
 }
 0x44fc31 => {
  { let v: u32 = 0x47ceacu32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x44fc43); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  cpu.poll(); pc = 0x44fb8d; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0044fc4c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44fc4c); }
 let mut pc: u32 = 0x44fc4c;
 loop { match pc {
 0x44fc4c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { cpu.sub32(cpu.ebx, 0x0u32); }
  if (cpu.sf != cpu.of) { pc = 0x44fc62; continue; }
  pc = 0x44fc5d; continue;
 }
 0x44fc5d => {
  { cpu.sub32(cpu.ebx, 0x9u32); }
  if (cpu.sf != cpu.of) { pc = 0x44fc77; continue; }
  pc = 0x44fc62; continue;
 }
 0x44fc62 => {
  { let v: u32 = 0x47ceeau32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x44fc74); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x44fc77; continue;
 }
 0x44fc77 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x44fc8a); f_0044fb60(cpu);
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
pub fn f_0044fc98(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44fc98); }
 let mut pc: u32 = 0x44fc98;
 loop { match pc {
 0x44fc98 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x44fca6; continue;
 }
 0x44fca6 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xeu32; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x44fcbf); f_0044fb60(cpu);
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x44fcc9); f_0043da34(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x44fce8; continue; }
  pc = 0x44fccd; continue;
 }
 0x44fccd => {
  { let v: u32 = cpu.r32(0x47cdd0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.edx | 0x1u32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x47cdd0u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x44fce5); f_00464915(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x44fce8; continue;
 }
 0x44fce8 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xeu32; cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x44fd01); f_0044fb60(cpu);
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x44fd0e); f_0043da34(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x44fd64; continue; }
  pc = 0x44fd16; continue;
 }
 0x44fd16 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x44fd1f); f_00464915(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xeu32; cpu.ecx = v; }
  { let v: u32 = 0x2u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x44fd38); f_0044fb60(cpu);
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x44fd45); f_0043da34(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x44fd64; continue; }
  pc = 0x44fd49; continue;
 }
 0x44fd49 => {
  { let v: u32 = cpu.r32(0x47cdd0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.edx | 0x2u32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x47cdd0u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x44fd61); f_00464915(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x44fd64; continue;
 }
 0x44fd64 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xeu32; cpu.ecx = v; }
  { let v: u32 = 0x3u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x44fd7d); f_0044fb60(cpu);
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x44fd87); f_0043da34(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x44fdb4; continue; }
  pc = 0x44fd8d; continue;
 }
 0x44fd8d => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ebx.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x47cf15u32; cpu.push(v); }
  cpu.push(0x44fd9e); f_00442884(cpu);
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x47cdd0u32.wrapping_add(cpu.eax.wrapping_mul(8))) | 0x4u32; cpu.w32(0x47cdd0u32.wrapping_add(cpu.eax.wrapping_mul(8)), v); }
  cpu.push(0x44fdb1); f_00464915(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x44fdb4; continue;
 }
 0x44fdb4 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x10u32); cpu.edi = v; }
  { cpu.sub32(cpu.ebx, 0x9u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x44fca6; continue; }
  pc = 0x44fdc1; continue;
 }
 0x44fdc1 => {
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
pub fn f_0044fdd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44fdd0); }
 let mut pc: u32 = 0x44fdd0;
 loop { match pc {
 0x44fdd0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x47ce60u32); cpu.eax = v; }
  { let v: u32 = 0x5c2660u32; cpu.edx = v; }
  { let v: u32 = 0xeu32; cpu.ecx = v; }
  { let v: u32 = 0x2u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x44fdf1); f_0044fb60(cpu);
  { let v: u32 = 0x5c2660u32; cpu.eax = v; }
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
pub fn f_0044fe00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44fe00); }
 let mut pc: u32 = 0x44fe00;
 loop { match pc {
 0x44fe00 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x47ce64u32); cpu.eax = v; }
  { let v: u32 = 0x5c2670u32; cpu.edx = v; }
  { let v: u32 = 0xeu32; cpu.ecx = v; }
  { let v: u32 = 0x3u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x44fe21); f_0044fb60(cpu);
  { let v: u32 = 0x5c2670u32; cpu.eax = v; }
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
pub fn f_0044fe30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44fe30); }
 let mut pc: u32 = 0x44fe30;
 loop { match pc {
 0x44fe30 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x47ce60u32); cpu.eax = v; }
  { let v: u32 = 0x5c2680u32; cpu.edx = v; }
  { let v: u32 = 0xeu32; cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x44fe51); f_0044fb60(cpu);
  { let v: u32 = 0x5c2680u32; cpu.eax = v; }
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
pub fn f_0044fe60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x44fe60); }
 let mut pc: u32 = 0x44fe60;
 loop { match pc {
 0x44fe60 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x47cf29u32; cpu.push(v); }
  cpu.push(0x44fe74); f_00442884(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.ebx, 0x0u32); }
  if (cpu.sf != cpu.of) { pc = 0x44ffe9; continue; }
  pc = 0x44fe80; continue;
 }
 0x44fe80 => {
  { cpu.sub32(cpu.ebx, 0x9u32); }
  if (cpu.sf == cpu.of) { pc = 0x44ffe9; continue; }
  pc = 0x44fe89; continue;
 }
 0x44fe89 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ebx.wrapping_mul(1)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.edi, 3u32); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x47cdd0u32.wrapping_add(cpu.eax.wrapping_mul(8))); cpu.esi = v; }
  { cpu.and32(cpu.esi, 0x1u32); }
  if cpu.zf { pc = 0x44fea8; continue; }
  pc = 0x44fea0; continue;
 }
 0x44fea0 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x47ce68u32, v); }
  pc = 0x44fed4; continue;
 }
 0x44fea8 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x44feac; continue;
 }
 0x44feac => {
  { let v: u32 = cpu.r32(0x47cdd0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, 0x1u32); }
  if !cpu.zf { pc = 0x44fec5; continue; }
  pc = 0x44feba; continue;
 }
 0x44feba => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x10u32); cpu.eax = v; }
  { cpu.sub32(cpu.edx, 0x9u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x44feac; continue; }
  pc = 0x44fec3; continue;
 }
 0x44fec3 => {
  pc = 0x44fecb; continue;
 }
 0x44fec5 => {
  { let v: u32 = cpu.edx; cpu.w32(0x47ce68u32, v); }
  pc = 0x44fecb; continue;
 }
 0x44fecb => {
  { cpu.sub32(cpu.edx, 0x9u32); }
  if (cpu.sf == cpu.of) { pc = 0x44ffcf; continue; }
  pc = 0x44fed4; continue;
 }
 0x44fed4 => {
  { cpu.and32(cpu.esi, 0x2u32); }
  { let v: u32 = cpu.r32(0x47ce60u32); cpu.esi = v; }
  if cpu.zf { pc = 0x44feef; continue; }
  pc = 0x44fee2; continue;
 }
 0x44fee2 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x47ce60u32, v); }
  { let v: u32 = cpu.r32(0x47ce60u32); cpu.eax = v; }
  pc = 0x44ff20; continue;
 }
 0x44feef => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x44fef3; continue;
 }
 0x44fef3 => {
  { let v: u32 = cpu.r32(0x47cdd0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, 0x2u32); }
  if !cpu.zf { pc = 0x44ff0c; continue; }
  pc = 0x44ff01; continue;
 }
 0x44ff01 => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x10u32); cpu.eax = v; }
  { cpu.sub32(cpu.edx, 0x9u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x44fef3; continue; }
  pc = 0x44ff0a; continue;
 }
 0x44ff0a => {
  pc = 0x44ff12; continue;
 }
 0x44ff0c => {
  { let v: u32 = cpu.edx; cpu.w32(0x47ce60u32, v); }
  pc = 0x44ff12; continue;
 }
 0x44ff12 => {
  { cpu.sub32(cpu.edx, 0x9u32); }
  if (cpu.sf == cpu.of) { pc = 0x44ffb6; continue; }
  pc = 0x44ff1b; continue;
 }
 0x44ff1b => {
  { let v: u32 = cpu.r32(0x47ce60u32); cpu.eax = v; }
  pc = 0x44ff20; continue;
 }
 0x44ff20 => {
  { cpu.sub32(cpu.esi, cpu.eax); }
  if !cpu.zf { pc = 0x44ff2c; continue; }
  pc = 0x44ff24; continue;
 }
 0x44ff24 => {
  { let v: u32 = cpu.r32(0x47cdd0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  pc = 0x44ff3c; continue;
 }
 0x44ff2c => {
  cpu.push(0x44ff31); f_00445e74(cpu);
  cpu.push(0x44ff36); f_00445d88(cpu);
  { let v: u32 = cpu.r32(0x47cdd0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  pc = 0x44ff3c; continue;
 }
 0x44ff3c => {
  { cpu.and32(cpu.eax, 0x4u32); }
  if !cpu.zf { pc = 0x44ffae; continue; }
  pc = 0x44ff48; continue;
 }
 0x44ff48 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x47cfacu32; cpu.push(v); }
  cpu.push(0x44ff53); f_00442884(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x44ff5a; continue;
 }
 0x44ff5a => {
  { let v: u32 = cpu.r32(0x47cdd0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, 0x4u32); }
  if !cpu.zf { pc = 0x44ff73; continue; }
  pc = 0x44ff68; continue;
 }
 0x44ff68 => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x10u32); cpu.eax = v; }
  { cpu.sub32(cpu.edx, 0x9u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x44ff5a; continue; }
  pc = 0x44ff71; continue;
 }
 0x44ff71 => {
  pc = 0x44ff79; continue;
 }
 0x44ff73 => {
  { let v: u32 = cpu.edx; cpu.w32(0x47ce64u32, v); }
  pc = 0x44ff79; continue;
 }
 0x44ff79 => {
  { cpu.sub32(cpu.edx, 0x9u32); }
  if (cpu.sf == cpu.of) { pc = 0x44ff9d; continue; }
  pc = 0x44ff7e; continue;
 }
 0x44ff7e => {
  { let v: u32 = cpu.r32(0x47ce64u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x47cfe5u32; cpu.push(v); }
  cpu.push(0x44ff8e); f_00442884(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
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
 0x44ff9d => {
  { let v: u32 = 0x47cfc3u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x44ffac); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x44ff7e; continue;
 }
 0x44ffae => {
  { let v: u32 = cpu.ebx; cpu.w32(0x47ce64u32, v); }
  cpu.poll(); pc = 0x44ff7e; continue;
 }
 0x44ffb6 => {
  { let v: u32 = 0x47cf89u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x44ffc5); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0x47ce60u32); cpu.eax = v; }
  cpu.poll(); pc = 0x44ff20; continue;
 }
 0x44ffcf => {
  { let v: u32 = 0x47cf68u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x44ffde); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0x47cdd0u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  cpu.poll(); pc = 0x44fed4; continue;
 }
 0x44ffe9 => {
  { let v: u32 = 0x47cf3eu32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x44fff8); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x44fe89; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00450000(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x450000); }
 let mut pc: u32 = 0x450000;
 loop { match pc {
 0x450000 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x45000d; continue;
 }
 0x45000d => {
  { let v: u32 = cpu.r32(0x47cdd4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x45001a); f_00464963(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x450038; continue; }
  pc = 0x450021; continue;
 }
 0x450021 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x10u32); cpu.ebx = v; }
  { cpu.sub32(cpu.esi, 0x9u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x45000d; continue; }
  pc = 0x45002a; continue;
 }
 0x45002a => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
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
 0x450038 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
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
pub fn f_00450002(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x450002); }
 let mut pc: u32 = 0x450002;
 loop { match pc {
 0x450002 => {
  cpu.unimplemented(0x450002, "In");
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x45000d; continue;
 }
 0x45000d => {
  { let v: u32 = cpu.r32(0x47cdd4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x45001a); f_00464963(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x450038; continue; }
  pc = 0x450021; continue;
 }
 0x450021 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x10u32); cpu.ebx = v; }
  { cpu.sub32(cpu.esi, 0x9u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x45000d; continue; }
  pc = 0x45002a; continue;
 }
 0x45002a => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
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
 0x450038 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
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
pub fn f_00450020(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x450020); }
 let mut pc: u32 = 0x450020;
 loop { match pc {
 0x45000d => {
  { let v: u32 = cpu.r32(0x47cdd4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x45001a); f_00464963(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x450038; continue; }
  pc = 0x450021; continue;
 }
 0x450020 => {
  { cpu.pop(); }
  pc = 0x450021; continue;
 }
 0x450021 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x10u32); cpu.ebx = v; }
  { cpu.sub32(cpu.esi, 0x9u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x45000d; continue; }
  pc = 0x45002a; continue;
 }
 0x45002a => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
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
 0x450038 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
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
pub fn f_00450048(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x450048); }
 let mut pc: u32 = 0x450048;
 loop { match pc {
 0x450048 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x0u32); }
  if (cpu.sf != cpu.of) { pc = 0x45005a; continue; }
  pc = 0x450055; continue;
 }
 0x450055 => {
  { cpu.sub32(cpu.ecx, 0x9u32); }
  if (cpu.sf != cpu.of) { pc = 0x45006f; continue; }
  pc = 0x45005a; continue;
 }
 0x45005a => {
  { let v: u32 = 0x47cffeu32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x45006c); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x45006f; continue;
 }
 0x45006f => {
  { let v: u32 = cpu.ecx.wrapping_add(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x47cdd4u32.wrapping_add(cpu.ecx.wrapping_mul(8))); cpu.eax = v; }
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
pub fn f_0045004d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45004d); }
 let mut pc: u32 = 0x45004d;
 loop { match pc {
 0x45004d => {
  { let v: u8 = cpu.or8(cpu.r8(0xf983c8u32.wrapping_add(cpu.ebx)), (cpu.ecx as u8)); cpu.w8(0xf983c8u32.wrapping_add(cpu.ebx), v); }
  if (cpu.sf != cpu.of) { pc = 0x45005a; continue; }
  pc = 0x450055; continue;
 }
 0x450055 => {
  { cpu.sub32(cpu.ecx, 0x9u32); }
  if (cpu.sf != cpu.of) { pc = 0x45006f; continue; }
  pc = 0x45005a; continue;
 }
 0x45005a => {
  { let v: u32 = 0x47cffeu32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x45006c); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x45006f; continue;
 }
 0x45006f => {
  { let v: u32 = cpu.ecx.wrapping_add(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x47cdd4u32.wrapping_add(cpu.ecx.wrapping_mul(8))); cpu.eax = v; }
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
pub fn f_00450084(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x450084); }
 let mut pc: u32 = 0x450084;
 loop { match pc {
 0x450084 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  pc = 0x45008d; continue;
 }
 0x45008d => {
  { let v: u32 = cpu.r32(0x47cdd0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x10u32); cpu.edx = v; }
  { cpu.and32(cpu.ecx, 0x1u32); }
  if cpu.zf { pc = 0x45009f; continue; }
  pc = 0x45009e; continue;
 }
 0x45009e => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x45009f; continue;
 }
 0x45009f => {
  { cpu.sub32(cpu.edx, 0x90u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x45008d; continue; }
  pc = 0x4500a7; continue;
 }
 0x4500a7 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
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
pub fn f_004500b4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4500b4); }
 let mut pc: u32 = 0x4500b4;
 loop { match pc {
 0x4500b4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x9u32); }
  if (cpu.sf == cpu.of) { pc = 0x4500e5; continue; }
  pc = 0x4500c3; continue;
 }
 0x4500c3 => {
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 4u32); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  pc = 0x4500ca; continue;
 }
 0x4500ca => {
  { let v: u32 = cpu.r32(0x47cdd0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, 0x1u32); }
  if !cpu.zf { pc = 0x450120; continue; }
  pc = 0x4500dc; continue;
 }
 0x4500dc => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x10u32); cpu.edx = v; }
  { cpu.sub32(cpu.eax, 0x9u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x4500ca; continue; }
  pc = 0x4500e5; continue;
 }
 0x4500e5 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x450106; continue; }
  pc = 0x4500ec; continue;
 }
 0x4500ec => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  pc = 0x4500f0; continue;
 }
 0x4500f0 => {
  { let v: u32 = cpu.r32(0x47cdd0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, 0x1u32); }
  if !cpu.zf { pc = 0x450112; continue; }
  pc = 0x4500fe; continue;
 }
 0x4500fe => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x10u32); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x4500f0; continue; }
  pc = 0x450106; continue;
 }
 0x450106 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x450112 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x450120 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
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
pub fn f_00450130(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x450130); }
 let mut pc: u32 = 0x450130;
 loop { match pc {
 0x450130 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  if (cpu.sf != cpu.of) { pc = 0x450151; continue; }
  pc = 0x45013a; continue;
 }
 0x45013a => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  pc = 0x45013c; continue;
 }
 0x45013c => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x47cdd0u32.wrapping_add(cpu.edx.wrapping_mul(8))); cpu.edx = v; }
  { cpu.and32(cpu.edx, 0x1u32); }
  if !cpu.zf { pc = 0x45018c; continue; }
  pc = 0x45014e; continue;
 }
 0x45014e => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if (cpu.sf == cpu.of) { cpu.poll(); pc = 0x45013c; continue; }
  pc = 0x450151; continue;
 }
 0x450151 => {
  { let v: u32 = 0x8u32; cpu.edx = v; }
  { cpu.sub32(cpu.ecx, 0x8u32); }
  if (cpu.sf == cpu.of) { pc = 0x450174; continue; }
  pc = 0x45015b; continue;
 }
 0x45015b => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  pc = 0x45015d; continue;
 }
 0x45015d => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x47cdd0u32.wrapping_add(cpu.edx.wrapping_mul(8))); cpu.edx = v; }
  { cpu.and32(cpu.edx, 0x1u32); }
  if !cpu.zf { pc = 0x45017f; continue; }
  pc = 0x45016f; continue;
 }
 0x45016f => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (!cpu.zf && cpu.sf == cpu.of) { cpu.poll(); pc = 0x45015d; continue; }
  pc = 0x450174; continue;
 }
 0x450174 => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45017f => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45018c => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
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
pub fn f_0045019c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45019c); }
 let mut pc: u32 = 0x45019c;
 loop { match pc {
 0x45019c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { cpu.sub32(cpu.ebx, 0x0u32); }
  if (cpu.sf != cpu.of) { pc = 0x4501b2; continue; }
  pc = 0x4501ad; continue;
 }
 0x4501ad => {
  { cpu.sub32(cpu.ebx, 0x9u32); }
  if (cpu.sf != cpu.of) { pc = 0x4501c7; continue; }
  pc = 0x4501b2; continue;
 }
 0x4501b2 => {
  { let v: u32 = 0x47d027u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4501c4); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x4501c7; continue;
 }
 0x4501c7 => {
  { let v: u32 = cpu.ebx.wrapping_add(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x47cdd8u32.wrapping_add(cpu.ebx.wrapping_mul(8)), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x47cddcu32.wrapping_add(cpu.ebx.wrapping_mul(8)), v); }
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
pub fn f_004501e4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4501e4); }
 let mut pc: u32 = 0x4501e4;
 loop { match pc {
 0x4501e4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x47cdd8u32.wrapping_add(cpu.edx.wrapping_mul(8))); cpu.eax = v; }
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
pub fn f_004501fc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4501fc); }
 let mut pc: u32 = 0x4501fc;
 loop { match pc {
 0x4501fc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x47cddcu32.wrapping_add(cpu.edx.wrapping_mul(8))); cpu.eax = v; }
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
pub fn f_00450214(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x450214); }
 let mut pc: u32 = 0x450214;
 loop { match pc {
 0x450214 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x47ce60u32); cpu.eax = v; }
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
pub fn f_00450228(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x450228); }
 let mut pc: u32 = 0x450228;
 loop { match pc {
 0x450228 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x47ce68u32); cpu.eax = v; }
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
pub fn f_0045023c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45023c); }
 let mut pc: u32 = 0x45023c;
 loop { match pc {
 0x45023c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x47ce64u32); cpu.eax = v; }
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
pub fn f_00450250(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x450250); }
 let mut pc: u32 = 0x450250;
 loop { match pc {
 0x450250 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0xffffffffu32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x60u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x5cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x68u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x64u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x74u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x70u32.wrapping_add(cpu.eax), v); }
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
pub fn f_00450274(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x450274); }
 let mut pc: u32 = 0x450274;
 loop { match pc {
 0x450274 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x450282); f_00450250(cpu);
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if !cpu.zf { pc = 0x4502a3; continue; }
  pc = 0x45028f; continue;
 }
 0x45028f => {
  { let v: u32 = cpu.r32(0xbcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if !cpu.zf { pc = 0x4502a3; continue; }
  pc = 0x45029c; continue;
 }
 0x45029c => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x4502a3); f_00449e64(cpu);
  pc = 0x4502a3; continue;
 }
 0x4502a3 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x4502ac); f_0044a4c0(cpu);
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4502e4; continue; }
  pc = 0x4502b6; continue;
 }
 0x4502b6 => {
  { cpu.sub32(cpu.r32(0xa4u32.wrapping_add(cpu.ebx)), 0xffffffffu32); }
  if cpu.zf { pc = 0x4502e4; continue; }
  pc = 0x4502bf; continue;
 }
 0x4502bf => {
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x4502cf); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x4502e4; continue; }
  pc = 0x4502d4; continue;
 }
 0x4502d4 => {
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x4502e4); f_0044a0a4(cpu);
  pc = 0x4502e4; continue;
 }
 0x4502e4 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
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
pub fn f_004502f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4502f0); }
 let mut pc: u32 = 0x4502f0;
 loop { match pc {
 0x4502f0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x20u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x45030e; continue;
 }
 0x45030e => {
  { cpu.sub32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x45032b; continue; }
  pc = 0x450314; continue;
 }
 0x450314 => {
  { cpu.sub32(cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x45032b; continue; }
  pc = 0x45031a; continue;
 }
 0x45031a => {
  { let v: u32 = 0x4u32; cpu.eax = v; }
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
 0x45032b => {
  { let v: u32 = cpu.esp.wrapping_add(0xffffffe0u32); cpu.esp = v; }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x450370); f_004510c8(cpu);
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x5u32); }
  if cpu.zf { pc = 0x4503f1; continue; }
  pc = 0x45037c; continue;
 }
 0x45037c => {
  { cpu.sub32(cpu.eax, 0x9u32); }
  if cpu.zf { pc = 0x4503e0; continue; }
  pc = 0x450385; continue;
 }
 0x450385 => {
  { cpu.sub32(cpu.eax, 0x6u32); }
  if cpu.zf { pc = 0x4503e0; continue; }
  pc = 0x45038e; continue;
 }
 0x45038e => {
  { cpu.and32(cpu.eax, 0x10u32); }
  if !cpu.zf { pc = 0x4503c9; continue; }
  pc = 0x450396; continue;
 }
 0x450396 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.zf { pc = 0x4503a5; continue; }
  pc = 0x45039d; continue;
 }
 0x45039d => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  pc = 0x4503af; continue;
 }
 0x4503a5 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { cpu.sub32(cpu.edi, cpu.edx); }
  if cpu.zf { pc = 0x4503b8; continue; }
  pc = 0x4503af; continue;
 }
 0x4503af => {
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  cpu.poll(); pc = 0x45030e; continue;
 }
 0x4503b8 => {
  { let v: u32 = 0x2u32; cpu.eax = v; }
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
 0x4503c9 => {
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x100u32); }
  if !cpu.zf { pc = 0x450402; continue; }
  pc = 0x4503d2; continue;
 }
 0x4503d2 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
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
 0x4503e0 => {
  { let v: u32 = 0x4u32; cpu.eax = v; }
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
 0x4503f1 => {
  { let v: u32 = 0x3u32; cpu.eax = v; }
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
 0x450402 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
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
pub fn f_00450414(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x450414); }
 let mut pc: u32 = 0x450414;
 loop { match pc {
 0x450414 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x70u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x74u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x450437); f_0045a39c(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x78u32.wrapping_add(cpu.ebx), v); }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x450448; continue; }
  pc = 0x45043f; continue;
 }
 0x45043f => {
  { cpu.sub32(cpu.r32(0xa0u32.wrapping_add(cpu.ebx)), 0x1u32); }
  if !cpu.zf { pc = 0x450454; continue; }
  pc = 0x450448; continue;
 }
 0x450448 => {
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
 0x450454 => {
  { let v = 0xe1u32; cpu.push(v); }
  { let v = 0x47d074u32; cpu.push(v); }
  cpu.push(0x450463); f_00442884(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  cpu.poll(); pc = 0x450448; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00450468(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x450468); }
 let mut pc: u32 = 0x450468;
 loop { match pc {
 0x450468 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.zf { pc = 0x450490; continue; }
  pc = 0x450482; continue;
 }
 0x450482 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if cpu.zf { pc = 0x4506be; continue; }
  pc = 0x450490; continue;
 }
 0x450490 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xc0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  cpu.push(0x4504a8); f_0045a39c(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4504bd; continue; }
  pc = 0x4504b4; continue;
 }
 0x4504b4 => {
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if cpu.zf { pc = 0x450656; continue; }
  pc = 0x4504bd; continue;
 }
 0x4504bd => {
  { cpu.sub32(cpu.esi, cpu.r32(0x7cu32.wrapping_add(cpu.ebx))); }
  if cpu.zf { pc = 0x450624; continue; }
  pc = 0x4504c6; continue;
 }
 0x4504c6 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x450624; continue; }
  pc = 0x4504ce; continue;
 }
 0x4504ce => {
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x4504db); f_0045a2b0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x450624; continue; }
  pc = 0x4504e3; continue;
 }
 0x4504e3 => {
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  cpu.push(0x4504ed); f_0042a5b4(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4505a1; continue; }
  pc = 0x4504f5; continue;
 }
 0x4504f5 => {
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if cpu.zf { pc = 0x4506a1; continue; }
  pc = 0x4504fe; continue;
 }
 0x4504fe => {
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  cpu.push(0x450508); f_00429a0c(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if cpu.zf { pc = 0x450595; continue; }
  pc = 0x450513; continue;
 }
 0x450513 => {
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xc0u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x450525); f_0042c584(cpu);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x450673; continue; }
  pc = 0x45052e; continue;
 }
 0x45052e => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x45053b); f_004502f0(cpu);
  { cpu.sub32(cpu.eax, 0x3u32); }
  if cpu.zf { pc = 0x450571; continue; }
  pc = 0x450540; continue;
 }
 0x450540 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x450547); f_0042c5c0(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x64u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x450551); f_0042c608(cpu);
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x68u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x450563); f_0045a39c(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x6cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xc4u32.wrapping_add(cpu.ebx), v); }
  pc = 0x450643; continue;
 }
 0x450571 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x64u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x68u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  cpu.push(0x45058d); f_0045a39c(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x6cu32.wrapping_add(cpu.ebx), v); }
  pc = 0x450643; continue;
 }
 0x450595 => {
  { let v: u32 = 0xffffffffu32; cpu.w32(0x6cu32.wrapping_add(cpu.ebx), v); }
  pc = 0x450643; continue;
 }
 0x4505a1 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x4505a8); f_0042c584(cpu);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x4505de; continue; }
  pc = 0x4505ad; continue;
 }
 0x4505ad => {
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x4505ba); f_0042a660(cpu);
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x64u32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  cpu.push(0x4505c6); f_0045a678(cpu);
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x4505d6); f_0045a39c(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x6cu32.wrapping_add(cpu.ebx), v); }
  pc = 0x450643; continue;
 }
 0x4505de => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x4505eb); f_004502f0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x450603; continue; }
  pc = 0x4505ef; continue;
 }
 0x4505ef => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x450603); f_0042ad9c(cpu);
  pc = 0x450603; continue;
 }
 0x450603 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x64u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x68u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  cpu.push(0x45061f); f_0045a39c(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x6cu32.wrapping_add(cpu.ebx), v); }
  pc = 0x450643; continue;
 }
 0x450624 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x64u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x68u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  cpu.push(0x450640); f_0045a39c(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x6cu32.wrapping_add(cpu.ebx), v); }
  pc = 0x450643; continue;
 }
 0x450643 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x84u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x450656 => {
  { let v = 0x103u32; cpu.push(v); }
  { let v = 0x47d074u32; cpu.push(v); }
  cpu.push(0x450665); f_00442884(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x450673 => {
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x450680); f_0042a660(cpu);
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x64u32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  cpu.push(0x45068c); f_0045a678(cpu);
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x45069c); f_0045a39c(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x6cu32.wrapping_add(cpu.ebx), v); }
  cpu.poll(); pc = 0x450643; continue;
 }
 0x4506a1 => {
  { let v = 0x132u32; cpu.push(v); }
  { let v = 0x47d074u32; cpu.push(v); }
  cpu.push(0x4506b0); f_00442884(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4506be => {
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
pub fn f_004506cc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4506cc); }
 let mut pc: u32 = 0x4506cc;
 loop { match pc {
 0x4506cc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x60u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x84u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xc0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x4506f1); f_00449ec0(cpu);
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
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
pub fn f_004506fc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4506fc); }
 let mut pc: u32 = 0x4506fc;
 loop { match pc {
 0x4506fc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x50u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = 0xffffffb0u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x45072b; continue; }
  pc = 0x45071d; continue;
 }
 0x45071d => {
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x60u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if cpu.zf { pc = 0x4510b9; continue; }
  pc = 0x45072b; continue;
 }
 0x45072b => {
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffbcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffb8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffb0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffb4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x45074e); f_004649b7(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0x6u32); }
  if (cpu.sf == cpu.of) { pc = 0x4507cc; continue; }
  pc = 0x45075a; continue;
 }
 0x45075a => {
  { let v: u32 = cpu.r32(0xffffffb8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x45076b); f_004649b7(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (cpu.sf == cpu.of) { pc = 0x4507cc; continue; }
  pc = 0x450777; continue;
 }
 0x450777 => {
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffb0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if !cpu.zf { pc = 0x45078f; continue; }
  pc = 0x450781; continue;
 }
 0x450781 => {
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if cpu.zf { pc = 0x4510a6; continue; }
  pc = 0x45078f; continue;
 }
 0x45078f => {
  { cpu.sub32(cpu.r32(0xa0u32.wrapping_add(cpu.esi)), 0x1u32); }
  if cpu.zf { pc = 0x4507b9; continue; }
  pc = 0x450798; continue;
 }
 0x450798 => {
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esi); cpu.ebx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x4507ae); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x450f4c; continue; }
  pc = 0x4507b7; continue;
 }
 0x4507b7 => {
  pc = 0x4507bf; continue;
 }
 0x4507b9 => {
  { let v: u32 = 0x20u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esi); cpu.ebx = v; }
  pc = 0x4507bf; continue;
 }
 0x4507bf => {
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x4507cc); f_00450468(cpu);
  pc = 0x4507cc; continue;
 }
 0x4507cc => {
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  cpu.push(0x4507d7); f_0042afd4(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45082b; continue; }
  pc = 0x4507df; continue;
 }
 0x4507df => {
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = 0xffffffb0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x4507ed); f_0042b00c(cpu);
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffb0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4507fe); f_004649b7(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0x6u32); }
  if (cpu.sf == cpu.of) { pc = 0x45082b; continue; }
  pc = 0x450806; continue;
 }
 0x450806 => {
  { let v: u32 = cpu.r32(0xffffffb8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x450817); f_004649b7(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (cpu.sf == cpu.of) { pc = 0x45082b; continue; }
  pc = 0x45081f; continue;
 }
 0x45081f => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffb0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffb4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x45082b; continue;
 }
 0x45082b => {
  { let v: u32 = cpu.r32(0x9cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x450f21; continue; }
  pc = 0x450839; continue;
 }
 0x450839 => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x450f21; continue; }
  pc = 0x450847; continue;
 }
 0x450847 => {
  { let v: u32 = cpu.r32(0x8cu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x88u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { cpu.sub32(cpu.edx, 0x4u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x450b71; continue; }
  pc = 0x45085c; continue;
 }
 0x45085c => {
  { let v: u32 = cpu.r32(0x47d060u32.wrapping_add(cpu.edx.wrapping_mul(4))); cpu.edx = v; }
  cpu.poll(); pc = cpu.edx; continue;
 }
 0x450b71 => {
  { cpu.sub32(cpu.r32(0xffffffb0u32.wrapping_add(cpu.ebp)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x450b81; continue; }
  pc = 0x450b77; continue;
 }
 0x450b77 => {
  { cpu.sub32(cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)), 0xffffffffu32); }
  if cpu.zf { pc = 0x450f15; continue; }
  pc = 0x450b81; continue;
 }
 0x450b81 => {
  { let v: u32 = cpu.esp.wrapping_add(0xffffffe0u32); cpu.esp = v; }
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.ebx = v; }
  { let v: u32 = 0xffffffccu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xffffffd4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffb0u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffb8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0xffffffb0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x450be0); f_004510c8(cpu);
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x5u32); }
  if cpu.zf { pc = 0x450c97; continue; }
  pc = 0x450bef; continue;
 }
 0x450bef => {
  { let v: u32 = cpu.r32(0xffffffc8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if !cpu.zf { pc = 0x450c97; continue; }
  pc = 0x450bfd; continue;
 }
 0x450bfd => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffb8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  if !cpu.zf { pc = 0x450c97; continue; }
  pc = 0x450c0b; continue;
 }
 0x450c0b => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffe0u32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffb4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffb0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = 0xffffffb0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x450c61); f_004510c8(cpu);
  { let v: u32 = cpu.r32(0xffffffc8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if cpu.zf { pc = 0x450c73; continue; }
  pc = 0x450c6b; continue;
 }
 0x450c6b => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  pc = 0x450c97; continue;
 }
 0x450c73 => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffb8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if cpu.zf { pc = 0x450c85; continue; }
  pc = 0x450c7d; continue;
 }
 0x450c7d => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  pc = 0x450c97; continue;
 }
 0x450c85 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x450c97; continue;
 }
 0x450c97 => {
  { cpu.sub32(cpu.ebx, 0x5u32); }
  if cpu.zf { pc = 0x450ef4; continue; }
  pc = 0x450ca0; continue;
 }
 0x450ca0 => {
  { cpu.and32(cpu.ebx, 0x10u32); }
  if !cpu.zf { pc = 0x450d6c; continue; }
  pc = 0x450cac; continue;
 }
 0x450cac => {
  { cpu.sub32(cpu.ebx, 0xau32); }
  if cpu.zf { pc = 0x450d6c; continue; }
  pc = 0x450cb5; continue;
 }
 0x450cb5 => {
  { cpu.sub32(cpu.ebx, 0x9u32); }
  if cpu.zf { pc = 0x450d6c; continue; }
  pc = 0x450cbe; continue;
 }
 0x450cbe => {
  { cpu.sub32(cpu.ebx, 0x6u32); }
  if cpu.zf { pc = 0x450d6c; continue; }
  pc = 0x450cc7; continue;
 }
 0x450cc7 => {
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.and32(cpu.ecx, 0x8u32); }
  { let v: u32 = cpu.r32(0xffffffc8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  if cpu.zf { pc = 0x450ce0; continue; }
  pc = 0x450cd8; continue;
 }
 0x450cd8 => {
  { cpu.and32(cpu.ebx, 0x8u32); }
  if cpu.zf { pc = 0x450cfb; continue; }
  pc = 0x450ce0; continue;
 }
 0x450ce0 => {
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, 0x2u32); }
  if cpu.zf { pc = 0x450d5e; continue; }
  pc = 0x450cef; continue;
 }
 0x450cef => {
  { cpu.and32(cpu.ebx, 0x2u32); }
  if !cpu.zf { pc = 0x450d5e; continue; }
  pc = 0x450cfb; continue;
 }
 0x450cfb => {
  cpu.push(0x450d00); f_0042a078(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x450d2b; continue; }
  pc = 0x450d05; continue;
 }
 0x450d05 => {
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  cpu.push(0x450d10); f_0042a5b4(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x450d38; continue; }
  pc = 0x450d14; continue;
 }
 0x450d14 => {
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  cpu.push(0x450d1f); f_00429a0c(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0xffffffffu32); }
  if cpu.zf { pc = 0x450d38; continue; }
  pc = 0x450d26; continue;
 }
 0x450d26 => {
  pc = 0x451028; continue;
 }
 0x450d2b => {
  { let v: u32 = 0xffffffccu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  cpu.push(0x450d38); f_0042a114(cpu);
  pc = 0x450d38; continue;
 }
 0x450d38 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffc8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x450d4f); f_004506cc(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x80u32.wrapping_add(cpu.esi), v); }
  pc = 0x450f15; continue;
 }
 0x450d5e => {
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffbcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffb8u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x450b71; continue;
 }
 0x450d6c => {
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, 0x200u32); }
  if !cpu.zf { pc = 0x450ea7; continue; }
  pc = 0x450d7b; continue;
 }
 0x450d7b => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x450d8b); f_0045a39c(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  if cpu.zf { pc = 0x450dad; continue; }
  pc = 0x450d94; continue;
 }
 0x450d94 => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  cpu.push(0x450d9f); f_0045a2b0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x450da8; continue; }
  pc = 0x450da3; continue;
 }
 0x450da3 => {
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  pc = 0x450dad; continue;
 }
 0x450da8 => {
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  pc = 0x450dad; continue;
 }
 0x450dad => {
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  if !cpu.zf { pc = 0x45107f; continue; }
  pc = 0x450db5; continue;
 }
 0x450db5 => {
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x450e5f; continue; }
  pc = 0x450dc3; continue;
 }
 0x450dc3 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x450e1a; continue; }
  pc = 0x450dcc; continue;
 }
 0x450dcc => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x450f15; continue; }
  pc = 0x450dd5; continue;
 }
 0x450dd5 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = 0xffffffbcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0xffffffb8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x450deb); f_0042ad9c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffb8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x450e02); f_004506cc(cpu);
  { let v: u32 = 0x3u32; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x84u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x80u32.wrapping_add(cpu.esi), v); }
  pc = 0x450f15; continue;
 }
 0x450e1a => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = 0xffffffbcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0xffffffb8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x450e30); f_0042ad9c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffb8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x450e47); f_004506cc(cpu);
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x84u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x80u32.wrapping_add(cpu.esi), v); }
  pc = 0x450f15; continue;
 }
 0x450e5f => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x450e66); f_0042c5c0(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xffffffbcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x450e70); f_0042c608(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffb8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  cpu.push(0x450e89); f_004506cc(cpu);
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x84u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x80u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xc4u32.wrapping_add(cpu.esi), v); }
  pc = 0x450f15; continue;
 }
 0x450ea7 => {
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffbcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffb8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xffffffbcu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xffffffb8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x450ed1); f_00429ae0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffb8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x450ee8); f_004506cc(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x80u32.wrapping_add(cpu.esi), v); }
  pc = 0x450f15; continue;
 }
 0x450ef4 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffc8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x450f0b); f_004506cc(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x80u32.wrapping_add(cpu.esi), v); }
  pc = 0x450f15; continue;
 }
 0x450f15 => {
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
 0x450f21 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffb0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x450f38); f_004506cc(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x80u32.wrapping_add(cpu.esi), v); }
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
 0x450f4c => {
  { let v = 0x1cau32; cpu.push(v); }
  { let v = 0x47d074u32; cpu.push(v); }
  cpu.push(0x450f5b); f_00442884(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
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
 0x451028 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x45102f); f_0042c5c0(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x64u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x451039); f_0042c608(cpu);
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x68u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  cpu.push(0x45104b); f_0045a39c(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x6cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xc4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x45106b); f_004506cc(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x80u32.wrapping_add(cpu.esi), v); }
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
 0x45107f => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47d0a4u32; cpu.ecx = v; }
  { let v = 0x2e2u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x47d089u32; cpu.push(v); }
  cpu.push(0x451097); f_00442884(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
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
 0x4510a6 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x4510ad); f_00450274(cpu);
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
 0x4510b9 => {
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
pub fn f_00450865(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x450865); }
 let mut pc: u32 = 0x450865;
 loop { match pc {
 0x450865 => {
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffb8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x450872); f_0042a660(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45089b; continue; }
  pc = 0x450876; continue;
 }
 0x450876 => {
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = 0xffffffc0u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x90u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = 0xffffffc0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x450899); f_0045a678(cpu);
  pc = 0x4508bc; continue;
 }
 0x45089b => {
  { let v: u32 = 0x2u32; cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x90u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = 0xffffffc0u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0xffffffc0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x4508bc); f_0045a678(cpu);
  pc = 0x4508bc; continue;
 }
 0x4508bc => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x4508d2); f_004506cc(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x4508d9); f_0042c8f4(cpu);
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x450910; continue; }
  pc = 0x4508de; continue;
 }
 0x4508de => {
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x4508ef); f_004649b7(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0x6u32); }
  if (cpu.sf == cpu.of) { pc = 0x450910; continue; }
  pc = 0x4508f7; continue;
 }
 0x4508f7 => {
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x60u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x450908); f_004649b7(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (cpu.sf != cpu.of) { pc = 0x450927; continue; }
  pc = 0x450910; continue;
 }
 0x450910 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x80u32.wrapping_add(cpu.esi), v); }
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
 0x450927 => {
  { let v: u32 = 0x3u32; cpu.edx = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.esi); cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esi); cpu.edi = v; }
  pc = 0x450946; continue;
 }
 0x450946 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x450964; continue; }
  pc = 0x45094b; continue;
 }
 0x45094b => {
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x45095b); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x450f6a; continue; }
  pc = 0x450964; continue;
 }
 0x450964 => {
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x450971); f_00450468(cpu);
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffb0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffb4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x450b71; continue;
 }
 0x450b71 => {
  { cpu.sub32(cpu.r32(0xffffffb0u32.wrapping_add(cpu.ebp)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x450b81; continue; }
  pc = 0x450b77; continue;
 }
 0x450b77 => {
  { cpu.sub32(cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)), 0xffffffffu32); }
  if cpu.zf { pc = 0x450f15; continue; }
  pc = 0x450b81; continue;
 }
 0x450b81 => {
  { let v: u32 = cpu.esp.wrapping_add(0xffffffe0u32); cpu.esp = v; }
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.ebx = v; }
  { let v: u32 = 0xffffffccu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xffffffd4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffb0u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffb8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0xffffffb0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x450be0); f_004510c8(cpu);
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x5u32); }
  if cpu.zf { pc = 0x450c97; continue; }
  pc = 0x450bef; continue;
 }
 0x450bef => {
  { let v: u32 = cpu.r32(0xffffffc8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if !cpu.zf { pc = 0x450c97; continue; }
  pc = 0x450bfd; continue;
 }
 0x450bfd => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffb8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  if !cpu.zf { pc = 0x450c97; continue; }
  pc = 0x450c0b; continue;
 }
 0x450c0b => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffe0u32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffb4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffb0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = 0xffffffb0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x450c61); f_004510c8(cpu);
  { let v: u32 = cpu.r32(0xffffffc8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if cpu.zf { pc = 0x450c73; continue; }
  pc = 0x450c6b; continue;
 }
 0x450c6b => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  pc = 0x450c97; continue;
 }
 0x450c73 => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffb8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if cpu.zf { pc = 0x450c85; continue; }
  pc = 0x450c7d; continue;
 }
 0x450c7d => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  pc = 0x450c97; continue;
 }
 0x450c85 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x450c97; continue;
 }
 0x450c97 => {
  { cpu.sub32(cpu.ebx, 0x5u32); }
  if cpu.zf { pc = 0x450ef4; continue; }
  pc = 0x450ca0; continue;
 }
 0x450ca0 => {
  { cpu.and32(cpu.ebx, 0x10u32); }
  if !cpu.zf { pc = 0x450d6c; continue; }
  pc = 0x450cac; continue;
 }
 0x450cac => {
  { cpu.sub32(cpu.ebx, 0xau32); }
  if cpu.zf { pc = 0x450d6c; continue; }
  pc = 0x450cb5; continue;
 }
 0x450cb5 => {
  { cpu.sub32(cpu.ebx, 0x9u32); }
  if cpu.zf { pc = 0x450d6c; continue; }
  pc = 0x450cbe; continue;
 }
 0x450cbe => {
  { cpu.sub32(cpu.ebx, 0x6u32); }
  if cpu.zf { pc = 0x450d6c; continue; }
  pc = 0x450cc7; continue;
 }
 0x450cc7 => {
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.and32(cpu.ecx, 0x8u32); }
  { let v: u32 = cpu.r32(0xffffffc8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  if cpu.zf { pc = 0x450ce0; continue; }
  pc = 0x450cd8; continue;
 }
 0x450cd8 => {
  { cpu.and32(cpu.ebx, 0x8u32); }
  if cpu.zf { pc = 0x450cfb; continue; }
  pc = 0x450ce0; continue;
 }
 0x450ce0 => {
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, 0x2u32); }
  if cpu.zf { pc = 0x450d5e; continue; }
  pc = 0x450cef; continue;
 }
 0x450cef => {
  { cpu.and32(cpu.ebx, 0x2u32); }
  if !cpu.zf { pc = 0x450d5e; continue; }
  pc = 0x450cfb; continue;
 }
 0x450cfb => {
  cpu.push(0x450d00); f_0042a078(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x450d2b; continue; }
  pc = 0x450d05; continue;
 }
 0x450d05 => {
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  cpu.push(0x450d10); f_0042a5b4(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x450d38; continue; }
  pc = 0x450d14; continue;
 }
 0x450d14 => {
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  cpu.push(0x450d1f); f_00429a0c(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0xffffffffu32); }
  if cpu.zf { pc = 0x450d38; continue; }
  pc = 0x450d26; continue;
 }
 0x450d26 => {
  pc = 0x451028; continue;
 }
 0x450d2b => {
  { let v: u32 = 0xffffffccu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  cpu.push(0x450d38); f_0042a114(cpu);
  pc = 0x450d38; continue;
 }
 0x450d38 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffc8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x450d4f); f_004506cc(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x80u32.wrapping_add(cpu.esi), v); }
  pc = 0x450f15; continue;
 }
 0x450d5e => {
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffbcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffb8u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x450b71; continue;
 }
 0x450d6c => {
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, 0x200u32); }
  if !cpu.zf { pc = 0x450ea7; continue; }
  pc = 0x450d7b; continue;
 }
 0x450d7b => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x450d8b); f_0045a39c(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  if cpu.zf { pc = 0x450dad; continue; }
  pc = 0x450d94; continue;
 }
 0x450d94 => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  cpu.push(0x450d9f); f_0045a2b0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x450da8; continue; }
  pc = 0x450da3; continue;
 }
 0x450da3 => {
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  pc = 0x450dad; continue;
 }
 0x450da8 => {
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  pc = 0x450dad; continue;
 }
 0x450dad => {
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  if !cpu.zf { pc = 0x45107f; continue; }
  pc = 0x450db5; continue;
 }
 0x450db5 => {
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x450e5f; continue; }
  pc = 0x450dc3; continue;
 }
 0x450dc3 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x450e1a; continue; }
  pc = 0x450dcc; continue;
 }
 0x450dcc => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x450f15; continue; }
  pc = 0x450dd5; continue;
 }
 0x450dd5 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = 0xffffffbcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0xffffffb8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x450deb); f_0042ad9c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffb8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x450e02); f_004506cc(cpu);
  { let v: u32 = 0x3u32; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x84u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x80u32.wrapping_add(cpu.esi), v); }
  pc = 0x450f15; continue;
 }
 0x450e1a => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = 0xffffffbcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0xffffffb8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x450e30); f_0042ad9c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffb8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x450e47); f_004506cc(cpu);
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x84u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x80u32.wrapping_add(cpu.esi), v); }
  pc = 0x450f15; continue;
 }
 0x450e5f => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x450e66); f_0042c5c0(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xffffffbcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x450e70); f_0042c608(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffb8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  cpu.push(0x450e89); f_004506cc(cpu);
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x84u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x80u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xc4u32.wrapping_add(cpu.esi), v); }
  pc = 0x450f15; continue;
 }
 0x450ea7 => {
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffbcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffb8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xffffffbcu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xffffffb8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x450ed1); f_00429ae0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffb8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x450ee8); f_004506cc(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x80u32.wrapping_add(cpu.esi), v); }
  pc = 0x450f15; continue;
 }
 0x450ef4 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffc8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x450f0b); f_004506cc(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x80u32.wrapping_add(cpu.esi), v); }
  pc = 0x450f15; continue;
 }
 0x450f15 => {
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
 0x450f6a => {
  { let v = 0x211u32; cpu.push(v); }
  { let v = 0x47d074u32; cpu.push(v); }
  cpu.push(0x450f79); f_00442884(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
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
 0x451028 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x45102f); f_0042c5c0(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x64u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x451039); f_0042c608(cpu);
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x68u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  cpu.push(0x45104b); f_0045a39c(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x6cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xc4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x45106b); f_004506cc(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x80u32.wrapping_add(cpu.esi), v); }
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
 0x45107f => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47d0a4u32; cpu.ecx = v; }
  { let v = 0x2e2u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x47d089u32; cpu.push(v); }
  cpu.push(0x451097); f_00442884(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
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
pub fn f_00450940(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x450940); }
 let mut pc: u32 = 0x450940;
 loop { match pc {
 0x450940 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esi); cpu.ebx = v; }
  { let v: u32 = 0x20u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x450964; continue; }
  pc = 0x45094b; continue;
 }
 0x45094b => {
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x45095b); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x450f6a; continue; }
  pc = 0x450964; continue;
 }
 0x450964 => {
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x450971); f_00450468(cpu);
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffb0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffb4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x450b71; continue;
 }
 0x450b71 => {
  { cpu.sub32(cpu.r32(0xffffffb0u32.wrapping_add(cpu.ebp)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x450b81; continue; }
  pc = 0x450b77; continue;
 }
 0x450b77 => {
  { cpu.sub32(cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)), 0xffffffffu32); }
  if cpu.zf { pc = 0x450f15; continue; }
  pc = 0x450b81; continue;
 }
 0x450b81 => {
  { let v: u32 = cpu.esp.wrapping_add(0xffffffe0u32); cpu.esp = v; }
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.ebx = v; }
  { let v: u32 = 0xffffffccu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xffffffd4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffb0u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffb8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0xffffffb0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x450be0); f_004510c8(cpu);
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x5u32); }
  if cpu.zf { pc = 0x450c97; continue; }
  pc = 0x450bef; continue;
 }
 0x450bef => {
  { let v: u32 = cpu.r32(0xffffffc8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if !cpu.zf { pc = 0x450c97; continue; }
  pc = 0x450bfd; continue;
 }
 0x450bfd => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffb8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  if !cpu.zf { pc = 0x450c97; continue; }
  pc = 0x450c0b; continue;
 }
 0x450c0b => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffe0u32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffb4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffb0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = 0xffffffb0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x450c61); f_004510c8(cpu);
  { let v: u32 = cpu.r32(0xffffffc8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if cpu.zf { pc = 0x450c73; continue; }
  pc = 0x450c6b; continue;
 }
 0x450c6b => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  pc = 0x450c97; continue;
 }
 0x450c73 => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffb8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if cpu.zf { pc = 0x450c85; continue; }
  pc = 0x450c7d; continue;
 }
 0x450c7d => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  pc = 0x450c97; continue;
 }
 0x450c85 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x450c97; continue;
 }
 0x450c97 => {
  { cpu.sub32(cpu.ebx, 0x5u32); }
  if cpu.zf { pc = 0x450ef4; continue; }
  pc = 0x450ca0; continue;
 }
 0x450ca0 => {
  { cpu.and32(cpu.ebx, 0x10u32); }
  if !cpu.zf { pc = 0x450d6c; continue; }
  pc = 0x450cac; continue;
 }
 0x450cac => {
  { cpu.sub32(cpu.ebx, 0xau32); }
  if cpu.zf { pc = 0x450d6c; continue; }
  pc = 0x450cb5; continue;
 }
 0x450cb5 => {
  { cpu.sub32(cpu.ebx, 0x9u32); }
  if cpu.zf { pc = 0x450d6c; continue; }
  pc = 0x450cbe; continue;
 }
 0x450cbe => {
  { cpu.sub32(cpu.ebx, 0x6u32); }
  if cpu.zf { pc = 0x450d6c; continue; }
  pc = 0x450cc7; continue;
 }
 0x450cc7 => {
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.and32(cpu.ecx, 0x8u32); }
  { let v: u32 = cpu.r32(0xffffffc8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  if cpu.zf { pc = 0x450ce0; continue; }
  pc = 0x450cd8; continue;
 }
 0x450cd8 => {
  { cpu.and32(cpu.ebx, 0x8u32); }
  if cpu.zf { pc = 0x450cfb; continue; }
  pc = 0x450ce0; continue;
 }
 0x450ce0 => {
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, 0x2u32); }
  if cpu.zf { pc = 0x450d5e; continue; }
  pc = 0x450cef; continue;
 }
 0x450cef => {
  { cpu.and32(cpu.ebx, 0x2u32); }
  if !cpu.zf { pc = 0x450d5e; continue; }
  pc = 0x450cfb; continue;
 }
 0x450cfb => {
  cpu.push(0x450d00); f_0042a078(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x450d2b; continue; }
  pc = 0x450d05; continue;
 }
 0x450d05 => {
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  cpu.push(0x450d10); f_0042a5b4(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x450d38; continue; }
  pc = 0x450d14; continue;
 }
 0x450d14 => {
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  cpu.push(0x450d1f); f_00429a0c(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0xffffffffu32); }
  if cpu.zf { pc = 0x450d38; continue; }
  pc = 0x450d26; continue;
 }
 0x450d26 => {
  pc = 0x451028; continue;
 }
 0x450d2b => {
  { let v: u32 = 0xffffffccu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  cpu.push(0x450d38); f_0042a114(cpu);
  pc = 0x450d38; continue;
 }
 0x450d38 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffc8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x450d4f); f_004506cc(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x80u32.wrapping_add(cpu.esi), v); }
  pc = 0x450f15; continue;
 }
 0x450d5e => {
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffbcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffb8u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x450b71; continue;
 }
 0x450d6c => {
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, 0x200u32); }
  if !cpu.zf { pc = 0x450ea7; continue; }
  pc = 0x450d7b; continue;
 }
 0x450d7b => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x450d8b); f_0045a39c(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  if cpu.zf { pc = 0x450dad; continue; }
  pc = 0x450d94; continue;
 }
 0x450d94 => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  cpu.push(0x450d9f); f_0045a2b0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x450da8; continue; }
  pc = 0x450da3; continue;
 }
 0x450da3 => {
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  pc = 0x450dad; continue;
 }
 0x450da8 => {
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  pc = 0x450dad; continue;
 }
 0x450dad => {
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  if !cpu.zf { pc = 0x45107f; continue; }
  pc = 0x450db5; continue;
 }
 0x450db5 => {
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x450e5f; continue; }
  pc = 0x450dc3; continue;
 }
 0x450dc3 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x450e1a; continue; }
  pc = 0x450dcc; continue;
 }
 0x450dcc => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x450f15; continue; }
  pc = 0x450dd5; continue;
 }
 0x450dd5 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = 0xffffffbcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0xffffffb8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x450deb); f_0042ad9c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffb8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x450e02); f_004506cc(cpu);
  { let v: u32 = 0x3u32; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x84u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x80u32.wrapping_add(cpu.esi), v); }
  pc = 0x450f15; continue;
 }
 0x450e1a => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = 0xffffffbcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0xffffffb8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x450e30); f_0042ad9c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffb8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x450e47); f_004506cc(cpu);
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x84u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x80u32.wrapping_add(cpu.esi), v); }
  pc = 0x450f15; continue;
 }
 0x450e5f => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x450e66); f_0042c5c0(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xffffffbcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x450e70); f_0042c608(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffb8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  cpu.push(0x450e89); f_004506cc(cpu);
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x84u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x80u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xc4u32.wrapping_add(cpu.esi), v); }
  pc = 0x450f15; continue;
 }
 0x450ea7 => {
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffbcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffb8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xffffffbcu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xffffffb8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x450ed1); f_00429ae0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffb8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x450ee8); f_004506cc(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x80u32.wrapping_add(cpu.esi), v); }
  pc = 0x450f15; continue;
 }
 0x450ef4 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffc8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x450f0b); f_004506cc(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x80u32.wrapping_add(cpu.esi), v); }
  pc = 0x450f15; continue;
 }
 0x450f15 => {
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
 0x450f6a => {
  { let v = 0x211u32; cpu.push(v); }
  { let v = 0x47d074u32; cpu.push(v); }
  cpu.push(0x450f79); f_00442884(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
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
 0x451028 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x45102f); f_0042c5c0(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x64u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x451039); f_0042c608(cpu);
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x68u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  cpu.push(0x45104b); f_0045a39c(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x6cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xc4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x45106b); f_004506cc(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x80u32.wrapping_add(cpu.esi), v); }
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
 0x45107f => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47d0a4u32; cpu.ecx = v; }
  { let v = 0x2e2u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x47d089u32; cpu.push(v); }
  cpu.push(0x451097); f_00442884(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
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
pub fn f_00450982(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x450982); }
 let mut pc: u32 = 0x450982;
 loop { match pc {
 0x450982 => {
  { let v: u32 = cpu.r32(0x90u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x94u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edi); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if !cpu.zf { pc = 0x4509a2; continue; }
  pc = 0x450999; continue;
 }
 0x450999 => {
  { cpu.sub32(cpu.ebx, cpu.r32(0x78u32.wrapping_add(cpu.esi))); }
  if cpu.zf { pc = 0x450fa6; continue; }
  pc = 0x4509a2; continue;
 }
 0x4509a2 => {
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  if (cpu.sf == cpu.of) { pc = 0x4509f2; continue; }
  pc = 0x4509ab; continue;
 }
 0x4509ab => {
  { let v: u32 = 0x3u32; cpu.edx = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  { let v: u32 = cpu.edx; cpu.w32(0x8cu32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x4509d4; continue; }
  pc = 0x4509bb; continue;
 }
 0x4509bb => {
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x4509cb); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x450f88; continue; }
  pc = 0x4509d4; continue;
 }
 0x4509d4 => {
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x4509e1); f_00450468(cpu);
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffb0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffb4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x450b71; continue;
 }
 0x4509f2 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0xffffffc0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x4509fc); f_0045a678(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffc0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffc4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x450a13); f_004506cc(cpu);
  { let v: u32 = cpu.dec32(cpu.r32(0x90u32.wrapping_add(cpu.esi))); cpu.w32(0x90u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x450a2a); f_004649b7(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0x6u32); }
  if (cpu.sf == cpu.of) { pc = 0x450a4b; continue; }
  pc = 0x450a32; continue;
 }
 0x450a32 => {
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x60u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x450a43); f_004649b7(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (cpu.sf != cpu.of) { pc = 0x450a57; continue; }
  pc = 0x450a4b; continue;
 }
 0x450a4b => {
  { let v: u32 = 0x1u32; cpu.w32(0x80u32.wrapping_add(cpu.esi), v); }
  pc = 0x450a61; continue;
 }
 0x450a57 => {
  { let v: u32 = 0x0u32; cpu.w32(0x80u32.wrapping_add(cpu.esi), v); }
  pc = 0x450a61; continue;
 }
 0x450a61 => {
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
 0x450b71 => {
  { cpu.sub32(cpu.r32(0xffffffb0u32.wrapping_add(cpu.ebp)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x450b81; continue; }
  pc = 0x450b77; continue;
 }
 0x450b77 => {
  { cpu.sub32(cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)), 0xffffffffu32); }
  if cpu.zf { pc = 0x450f15; continue; }
  pc = 0x450b81; continue;
 }
 0x450b81 => {
  { let v: u32 = cpu.esp.wrapping_add(0xffffffe0u32); cpu.esp = v; }
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.ebx = v; }
  { let v: u32 = 0xffffffccu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xffffffd4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffb0u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffb8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0xffffffb0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x450be0); f_004510c8(cpu);
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x5u32); }
  if cpu.zf { pc = 0x450c97; continue; }
  pc = 0x450bef; continue;
 }
 0x450bef => {
  { let v: u32 = cpu.r32(0xffffffc8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if !cpu.zf { pc = 0x450c97; continue; }
  pc = 0x450bfd; continue;
 }
 0x450bfd => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffb8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  if !cpu.zf { pc = 0x450c97; continue; }
  pc = 0x450c0b; continue;
 }
 0x450c0b => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffe0u32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffb4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffb0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = 0xffffffb0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x450c61); f_004510c8(cpu);
  { let v: u32 = cpu.r32(0xffffffc8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if cpu.zf { pc = 0x450c73; continue; }
  pc = 0x450c6b; continue;
 }
 0x450c6b => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  pc = 0x450c97; continue;
 }
 0x450c73 => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffb8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if cpu.zf { pc = 0x450c85; continue; }
  pc = 0x450c7d; continue;
 }
 0x450c7d => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  pc = 0x450c97; continue;
 }
 0x450c85 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x450c97; continue;
 }
 0x450c97 => {
  { cpu.sub32(cpu.ebx, 0x5u32); }
  if cpu.zf { pc = 0x450ef4; continue; }
  pc = 0x450ca0; continue;
 }
 0x450ca0 => {
  { cpu.and32(cpu.ebx, 0x10u32); }
  if !cpu.zf { pc = 0x450d6c; continue; }
  pc = 0x450cac; continue;
 }
 0x450cac => {
  { cpu.sub32(cpu.ebx, 0xau32); }
  if cpu.zf { pc = 0x450d6c; continue; }
  pc = 0x450cb5; continue;
 }
 0x450cb5 => {
  { cpu.sub32(cpu.ebx, 0x9u32); }
  if cpu.zf { pc = 0x450d6c; continue; }
  pc = 0x450cbe; continue;
 }
 0x450cbe => {
  { cpu.sub32(cpu.ebx, 0x6u32); }
  if cpu.zf { pc = 0x450d6c; continue; }
  pc = 0x450cc7; continue;
 }
 0x450cc7 => {
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.and32(cpu.ecx, 0x8u32); }
  { let v: u32 = cpu.r32(0xffffffc8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  if cpu.zf { pc = 0x450ce0; continue; }
  pc = 0x450cd8; continue;
 }
 0x450cd8 => {
  { cpu.and32(cpu.ebx, 0x8u32); }
  if cpu.zf { pc = 0x450cfb; continue; }
  pc = 0x450ce0; continue;
 }
 0x450ce0 => {
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, 0x2u32); }
  if cpu.zf { pc = 0x450d5e; continue; }
  pc = 0x450cef; continue;
 }
 0x450cef => {
  { cpu.and32(cpu.ebx, 0x2u32); }
  if !cpu.zf { pc = 0x450d5e; continue; }
  pc = 0x450cfb; continue;
 }
 0x450cfb => {
  cpu.push(0x450d00); f_0042a078(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x450d2b; continue; }
  pc = 0x450d05; continue;
 }
 0x450d05 => {
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  cpu.push(0x450d10); f_0042a5b4(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x450d38; continue; }
  pc = 0x450d14; continue;
 }
 0x450d14 => {
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  cpu.push(0x450d1f); f_00429a0c(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0xffffffffu32); }
  if cpu.zf { pc = 0x450d38; continue; }
  pc = 0x450d26; continue;
 }
 0x450d26 => {
  pc = 0x451028; continue;
 }
 0x450d2b => {
  { let v: u32 = 0xffffffccu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  cpu.push(0x450d38); f_0042a114(cpu);
  pc = 0x450d38; continue;
 }
 0x450d38 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffc8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x450d4f); f_004506cc(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x80u32.wrapping_add(cpu.esi), v); }
  pc = 0x450f15; continue;
 }
 0x450d5e => {
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffbcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffb8u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x450b71; continue;
 }
 0x450d6c => {
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, 0x200u32); }
  if !cpu.zf { pc = 0x450ea7; continue; }
  pc = 0x450d7b; continue;
 }
 0x450d7b => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x450d8b); f_0045a39c(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  if cpu.zf { pc = 0x450dad; continue; }
  pc = 0x450d94; continue;
 }
 0x450d94 => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  cpu.push(0x450d9f); f_0045a2b0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x450da8; continue; }
  pc = 0x450da3; continue;
 }
 0x450da3 => {
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  pc = 0x450dad; continue;
 }
 0x450da8 => {
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  pc = 0x450dad; continue;
 }
 0x450dad => {
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  if !cpu.zf { pc = 0x45107f; continue; }
  pc = 0x450db5; continue;
 }
 0x450db5 => {
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x450e5f; continue; }
  pc = 0x450dc3; continue;
 }
 0x450dc3 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x450e1a; continue; }
  pc = 0x450dcc; continue;
 }
 0x450dcc => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x450f15; continue; }
  pc = 0x450dd5; continue;
 }
 0x450dd5 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = 0xffffffbcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0xffffffb8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x450deb); f_0042ad9c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffb8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x450e02); f_004506cc(cpu);
  { let v: u32 = 0x3u32; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x84u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x80u32.wrapping_add(cpu.esi), v); }
  pc = 0x450f15; continue;
 }
 0x450e1a => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = 0xffffffbcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0xffffffb8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x450e30); f_0042ad9c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffb8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x450e47); f_004506cc(cpu);
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x84u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x80u32.wrapping_add(cpu.esi), v); }
  pc = 0x450f15; continue;
 }
 0x450e5f => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x450e66); f_0042c5c0(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xffffffbcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x450e70); f_0042c608(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffb8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  cpu.push(0x450e89); f_004506cc(cpu);
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x84u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x80u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xc4u32.wrapping_add(cpu.esi), v); }
  pc = 0x450f15; continue;
 }
 0x450ea7 => {
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffbcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffb8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xffffffbcu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xffffffb8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x450ed1); f_00429ae0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffb8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x450ee8); f_004506cc(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x80u32.wrapping_add(cpu.esi), v); }
  pc = 0x450f15; continue;
 }
 0x450ef4 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffc8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x450f0b); f_004506cc(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x80u32.wrapping_add(cpu.esi), v); }
  pc = 0x450f15; continue;
 }
 0x450f15 => {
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
 0x450f88 => {
  { let v = 0x25cu32; cpu.push(v); }
  { let v = 0x47d074u32; cpu.push(v); }
  cpu.push(0x450f97); f_00442884(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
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
 0x450fa6 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x450fbd); f_004506cc(cpu);
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x90u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x80u32.wrapping_add(cpu.esi), v); }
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
 0x451028 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x45102f); f_0042c5c0(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x64u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x451039); f_0042c608(cpu);
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x68u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  cpu.push(0x45104b); f_0045a39c(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x6cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xc4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x45106b); f_004506cc(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x80u32.wrapping_add(cpu.esi), v); }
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
 0x45107f => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47d0a4u32; cpu.ecx = v; }
  { let v = 0x2e2u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x47d089u32; cpu.push(v); }
  cpu.push(0x451097); f_00442884(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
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
pub fn f_00450a6d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x450a6d); }
 let mut pc: u32 = 0x450a6d;
 loop { match pc {
 0x450a6d => {
  { let v: u32 = cpu.r32(0x90u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x94u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edi); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if !cpu.zf { pc = 0x450a8d; continue; }
  pc = 0x450a84; continue;
 }
 0x450a84 => {
  { cpu.sub32(cpu.ebx, cpu.r32(0x78u32.wrapping_add(cpu.esi))); }
  if cpu.zf { pc = 0x450ff6; continue; }
  pc = 0x450a8d; continue;
 }
 0x450a8d => {
  { let v: u32 = 0x2u32.wrapping_add(cpu.edi); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x450a9a); f_0042c8f4(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x450af2; continue; }
  pc = 0x450aa5; continue;
 }
 0x450aa5 => {
  { let v: u32 = 0x3u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x450ad4; continue; }
  pc = 0x450abb; continue;
 }
 0x450abb => {
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x450acb); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x450fd8; continue; }
  pc = 0x450ad4; continue;
 }
 0x450ad4 => {
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x450ae1); f_00450468(cpu);
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffb0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffb4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x450b71; continue;
 }
 0x450af2 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0xffffffc0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x450aff); f_0045a678(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffc0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffc4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x450b16); f_004506cc(cpu);
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x90u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x450b2e); f_004649b7(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0x6u32); }
  if (cpu.sf == cpu.of) { pc = 0x450b4f; continue; }
  pc = 0x450b36; continue;
 }
 0x450b36 => {
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x60u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x450b47); f_004649b7(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (cpu.sf != cpu.of) { pc = 0x450b5b; continue; }
  pc = 0x450b4f; continue;
 }
 0x450b4f => {
  { let v: u32 = 0x1u32; cpu.w32(0x80u32.wrapping_add(cpu.esi), v); }
  pc = 0x450b65; continue;
 }
 0x450b5b => {
  { let v: u32 = 0x0u32; cpu.w32(0x80u32.wrapping_add(cpu.esi), v); }
  pc = 0x450b65; continue;
 }
 0x450b65 => {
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
 0x450b71 => {
  { cpu.sub32(cpu.r32(0xffffffb0u32.wrapping_add(cpu.ebp)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x450b81; continue; }
  pc = 0x450b77; continue;
 }
 0x450b77 => {
  { cpu.sub32(cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)), 0xffffffffu32); }
  if cpu.zf { pc = 0x450f15; continue; }
  pc = 0x450b81; continue;
 }
 0x450b81 => {
  { let v: u32 = cpu.esp.wrapping_add(0xffffffe0u32); cpu.esp = v; }
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.ebx = v; }
  { let v: u32 = 0xffffffccu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xffffffd4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffb0u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffb8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0xffffffb0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x450be0); f_004510c8(cpu);
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x5u32); }
  if cpu.zf { pc = 0x450c97; continue; }
  pc = 0x450bef; continue;
 }
 0x450bef => {
  { let v: u32 = cpu.r32(0xffffffc8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if !cpu.zf { pc = 0x450c97; continue; }
  pc = 0x450bfd; continue;
 }
 0x450bfd => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffb8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  if !cpu.zf { pc = 0x450c97; continue; }
  pc = 0x450c0b; continue;
 }
 0x450c0b => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffe0u32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffb4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffb0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = 0xffffffb0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x450c61); f_004510c8(cpu);
  { let v: u32 = cpu.r32(0xffffffc8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if cpu.zf { pc = 0x450c73; continue; }
  pc = 0x450c6b; continue;
 }
 0x450c6b => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  pc = 0x450c97; continue;
 }
 0x450c73 => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffb8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if cpu.zf { pc = 0x450c85; continue; }
  pc = 0x450c7d; continue;
 }
 0x450c7d => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  pc = 0x450c97; continue;
 }
 0x450c85 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x450c97; continue;
 }
 0x450c97 => {
  { cpu.sub32(cpu.ebx, 0x5u32); }
  if cpu.zf { pc = 0x450ef4; continue; }
  pc = 0x450ca0; continue;
 }
 0x450ca0 => {
  { cpu.and32(cpu.ebx, 0x10u32); }
  if !cpu.zf { pc = 0x450d6c; continue; }
  pc = 0x450cac; continue;
 }
 0x450cac => {
  { cpu.sub32(cpu.ebx, 0xau32); }
  if cpu.zf { pc = 0x450d6c; continue; }
  pc = 0x450cb5; continue;
 }
 0x450cb5 => {
  { cpu.sub32(cpu.ebx, 0x9u32); }
  if cpu.zf { pc = 0x450d6c; continue; }
  pc = 0x450cbe; continue;
 }
 0x450cbe => {
  { cpu.sub32(cpu.ebx, 0x6u32); }
  if cpu.zf { pc = 0x450d6c; continue; }
  pc = 0x450cc7; continue;
 }
 0x450cc7 => {
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.and32(cpu.ecx, 0x8u32); }
  { let v: u32 = cpu.r32(0xffffffc8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  if cpu.zf { pc = 0x450ce0; continue; }
  pc = 0x450cd8; continue;
 }
 0x450cd8 => {
  { cpu.and32(cpu.ebx, 0x8u32); }
  if cpu.zf { pc = 0x450cfb; continue; }
  pc = 0x450ce0; continue;
 }
 0x450ce0 => {
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, 0x2u32); }
  if cpu.zf { pc = 0x450d5e; continue; }
  pc = 0x450cef; continue;
 }
 0x450cef => {
  { cpu.and32(cpu.ebx, 0x2u32); }
  if !cpu.zf { pc = 0x450d5e; continue; }
  pc = 0x450cfb; continue;
 }
 0x450cfb => {
  cpu.push(0x450d00); f_0042a078(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x450d2b; continue; }
  pc = 0x450d05; continue;
 }
 0x450d05 => {
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  cpu.push(0x450d10); f_0042a5b4(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x450d38; continue; }
  pc = 0x450d14; continue;
 }
 0x450d14 => {
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  cpu.push(0x450d1f); f_00429a0c(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0xffffffffu32); }
  if cpu.zf { pc = 0x450d38; continue; }
  pc = 0x450d26; continue;
 }
 0x450d26 => {
  pc = 0x451028; continue;
 }
 0x450d2b => {
  { let v: u32 = 0xffffffccu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  cpu.push(0x450d38); f_0042a114(cpu);
  pc = 0x450d38; continue;
 }
 0x450d38 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffc8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x450d4f); f_004506cc(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x80u32.wrapping_add(cpu.esi), v); }
  pc = 0x450f15; continue;
 }
 0x450d5e => {
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffbcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffb8u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x450b71; continue;
 }
 0x450d6c => {
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, 0x200u32); }
  if !cpu.zf { pc = 0x450ea7; continue; }
  pc = 0x450d7b; continue;
 }
 0x450d7b => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x450d8b); f_0045a39c(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  if cpu.zf { pc = 0x450dad; continue; }
  pc = 0x450d94; continue;
 }
 0x450d94 => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  cpu.push(0x450d9f); f_0045a2b0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x450da8; continue; }
  pc = 0x450da3; continue;
 }
 0x450da3 => {
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  pc = 0x450dad; continue;
 }
 0x450da8 => {
  { let v: u32 = cpu.r32(0x6cu32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  pc = 0x450dad; continue;
 }
 0x450dad => {
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  if !cpu.zf { pc = 0x45107f; continue; }
  pc = 0x450db5; continue;
 }
 0x450db5 => {
  { let v: u32 = cpu.r32(0x84u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x450e5f; continue; }
  pc = 0x450dc3; continue;
 }
 0x450dc3 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x450e1a; continue; }
  pc = 0x450dcc; continue;
 }
 0x450dcc => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x450f15; continue; }
  pc = 0x450dd5; continue;
 }
 0x450dd5 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = 0xffffffbcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0xffffffb8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x450deb); f_0042ad9c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffb8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x450e02); f_004506cc(cpu);
  { let v: u32 = 0x3u32; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x84u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x80u32.wrapping_add(cpu.esi), v); }
  pc = 0x450f15; continue;
 }
 0x450e1a => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = 0xffffffbcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0xffffffb8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x450e30); f_0042ad9c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffb8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x450e47); f_004506cc(cpu);
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x84u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x80u32.wrapping_add(cpu.esi), v); }
  pc = 0x450f15; continue;
 }
 0x450e5f => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x450e66); f_0042c5c0(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xffffffbcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x450e70); f_0042c608(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffb8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  cpu.push(0x450e89); f_004506cc(cpu);
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x84u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x80u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xc4u32.wrapping_add(cpu.esi), v); }
  pc = 0x450f15; continue;
 }
 0x450ea7 => {
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffbcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffb8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xffffffbcu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xffffffb8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x450ed1); f_00429ae0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffb8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x450ee8); f_004506cc(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x80u32.wrapping_add(cpu.esi), v); }
  pc = 0x450f15; continue;
 }
 0x450ef4 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffc8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x450f0b); f_004506cc(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x80u32.wrapping_add(cpu.esi), v); }
  pc = 0x450f15; continue;
 }
 0x450f15 => {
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
 0x450fd8 => {
  { let v = 0x236u32; cpu.push(v); }
  { let v = 0x47d074u32; cpu.push(v); }
  cpu.push(0x450fe7); f_00442884(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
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
 0x450ff6 => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x90u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x451014); f_004506cc(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x80u32.wrapping_add(cpu.esi), v); }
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
 0x451028 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x45102f); f_0042c5c0(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x64u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x451039); f_0042c608(cpu);
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x68u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  cpu.push(0x45104b); f_0045a39c(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x6cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xc4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x45106b); f_004506cc(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x80u32.wrapping_add(cpu.esi), v); }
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
 0x45107f => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47d0a4u32; cpu.ecx = v; }
  { let v = 0x2e2u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x47d089u32; cpu.push(v); }
  cpu.push(0x451097); f_00442884(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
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
pub fn f_004510c8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4510c8); }
 let mut pc: u32 = 0x4510c8;
 loop { match pc {
 0x4510c8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x20u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  { let v: u32 = cpu.edi; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x45110b; continue; }
  pc = 0x4510fe; continue;
 }
 0x4510fe => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.edi)); cpu.edi = v; }
  pc = 0x45111d; continue;
 }
 0x45110b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0xffffffffu32); }
  if cpu.zf { pc = 0x45112a; continue; }
  pc = 0x451113; continue;
 }
 0x451113 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.edi)); cpu.edi = v; }
  { cpu.sub32(cpu.edx, cpu.edi); }
  if cpu.zf { pc = 0x45112a; continue; }
  pc = 0x45111d; continue;
 }
 0x45111d => {
  { cpu.sub32(cpu.edx, cpu.edi); }
  if !cpu.zf { pc = 0x45112f; continue; }
  pc = 0x451121; continue;
 }
 0x451121 => {
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x45112a; continue; }
  pc = 0x451126; continue;
 }
 0x451126 => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x45112f; continue; }
  pc = 0x45112a; continue;
 }
 0x45112a => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x45112f; continue;
 }
 0x45112f => {
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x45113b; continue; }
  pc = 0x451134; continue;
 }
 0x451134 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  pc = 0x45113d; continue;
 }
 0x45113b => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x45113d; continue;
 }
 0x45113d => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x451146); f_004649b7(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x45115a; continue; }
  pc = 0x451153; continue;
 }
 0x451153 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  pc = 0x45115c; continue;
 }
 0x45115a => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x45115c; continue;
 }
 0x45115c => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x451165); f_004649b7(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  cpu.push(0x451176); f_0045a3f4(cpu);
  { cpu.sub32(cpu.eax, 0x2710u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4511aa; continue; }
  pc = 0x45117e; continue;
 }
 0x45117e => {
  { cpu.sub32(cpu.eax, 0x7d0u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x451198; continue; }
  pc = 0x451186; continue;
 }
 0x451186 => {
  { let v: u32 = 0x6u32; cpu.eax = v; }
  { let v: u32 = 0x3u32; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4511ba; continue;
 }
 0x451198 => {
  { let v: u32 = 0x4u32; cpu.eax = v; }
  { let v: u32 = 0x2u32; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4511ba; continue;
 }
 0x4511aa => {
  { let v: u32 = 0x3u32; cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4511ba; continue;
 }
 0x4511ba => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x4511c9; continue; }
  pc = 0x4511be; continue;
 }
 0x4511be => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x451227; continue; }
  pc = 0x4511c9; continue;
 }
 0x4511c9 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4511d7; continue; }
  pc = 0x4511d0; continue;
 }
 0x4511d0 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4511f9; continue; }
  pc = 0x4511d7; continue;
 }
 0x4511d7 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x4511df; continue; }
  pc = 0x4511db; continue;
 }
 0x4511db => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x4511e2; continue;
 }
 0x4511df => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x4511e2; continue;
 }
 0x4511e2 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x4511ef; continue; }
  pc = 0x4511eb; continue;
 }
 0x4511eb => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x4511f2; continue;
 }
 0x4511ef => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x4511f2; continue;
 }
 0x4511f2 => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x451246; continue;
 }
 0x4511f9 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.edi; cpu.idiv32(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x45121b; continue; }
  pc = 0x45120d; continue;
 }
 0x45120d => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45121b; continue; }
  pc = 0x451214; continue;
 }
 0x451214 => {
  { let v: u32 = 0x1u32; cpu.edi = v; }
  pc = 0x451246; continue;
 }
 0x45121b => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x451246; continue; }
  pc = 0x451222; continue;
 }
 0x451222 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x451246; continue;
 }
 0x451227 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.imul2_32(cpu.edi, cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.edi; cpu.idiv32(v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x451246; continue; }
  pc = 0x451241; continue;
 }
 0x451241 => {
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  pc = 0x451246; continue;
 }
 0x451246 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x4512e9; continue; }
  pc = 0x451261; continue;
 }
 0x451261 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4512bc; continue; }
  pc = 0x45126c; continue;
 }
 0x45126c => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (cpu.sf != cpu.of) { pc = 0x451281; continue; }
  pc = 0x451273; continue;
 }
 0x451273 => {
  { let v: u32 = 0xffffffffu32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) | 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x4512ec; continue;
 }
 0x451281 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if cpu.zf { pc = 0x4512b4; continue; }
  pc = 0x451292; continue;
 }
 0x451292 => {
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (cpu.sf == cpu.of) { pc = 0x4512ec; continue; }
  pc = 0x45129a; continue;
 }
 0x45129a => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x4512aa; continue; }
  pc = 0x4512a1; continue;
 }
 0x4512a1 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4512ac; continue;
 }
 0x4512aa => {
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x4512ac; continue;
 }
 0x4512ac => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) | 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x4512ec; continue;
 }
 0x4512b4 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) | 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x4512ec; continue;
 }
 0x4512bc => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)).wrapping_add(cpu.ecx); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if cpu.zf { pc = 0x4512e4; continue; }
  pc = 0x4512c9; continue;
 }
 0x4512c9 => {
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4512ec; continue; }
  pc = 0x4512cd; continue;
 }
 0x4512cd => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x4512dd; continue; }
  pc = 0x4512d4; continue;
 }
 0x4512d4 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x4512df; continue;
 }
 0x4512dd => {
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x4512df; continue;
 }
 0x4512df => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) | 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x4512ec; continue;
 }
 0x4512e4 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) | 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x4512ec; continue;
 }
 0x4512e9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) | 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x4512ec; continue;
 }
 0x4512ec => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x451388; continue; }
  pc = 0x4512f8; continue;
 }
 0x4512f8 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x451358; continue; }
  pc = 0x451303; continue;
 }
 0x451303 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (cpu.sf != cpu.of) { pc = 0x45131a; continue; }
  pc = 0x45130a; continue;
 }
 0x45130a => {
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) | 0x4u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x45138b; continue;
 }
 0x45131a => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if cpu.zf { pc = 0x451350; continue; }
  pc = 0x45132c; continue;
 }
 0x45132c => {
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (cpu.sf == cpu.of) { pc = 0x45138b; continue; }
  pc = 0x451334; continue;
 }
 0x451334 => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x451345; continue; }
  pc = 0x45133b; continue;
 }
 0x45133b => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x451348; continue;
 }
 0x451345 => {
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  pc = 0x451348; continue;
 }
 0x451348 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) | 0x4u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x45138b; continue;
 }
 0x451350 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) | 0x4u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x45138b; continue;
 }
 0x451358 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.edi); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if cpu.zf { pc = 0x451383; continue; }
  pc = 0x451366; continue;
 }
 0x451366 => {
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x45138b; continue; }
  pc = 0x45136a; continue;
 }
 0x45136a => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x45137b; continue; }
  pc = 0x451371; continue;
 }
 0x451371 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x45137e; continue;
 }
 0x45137b => {
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  pc = 0x45137e; continue;
 }
 0x45137e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) | 0x4u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x45138b; continue;
 }
 0x451383 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) | 0x4u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x45138b; continue;
 }
 0x451388 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) | 0x4u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x45138b; continue;
 }
 0x45138b => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), 0x5u32); }
  if cpu.zf { pc = 0x451573; continue; }
  pc = 0x451394; continue;
 }
 0x451394 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x9cu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x451567; continue; }
  pc = 0x4513a5; continue;
 }
 0x4513a5 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x451567; continue; }
  pc = 0x4513b6; continue;
 }
 0x4513b6 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  cpu.push(0x4513cc); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x451491; continue; }
  pc = 0x4513d5; continue;
 }
 0x4513d5 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = 0x100u32; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x451417; continue; }
  pc = 0x4513ea; continue;
 }
 0x4513ea => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x4513f7); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x451417; continue; }
  pc = 0x4513fc; continue;
 }
 0x4513fc => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  cpu.push(0x45140e); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x451486; continue; }
  pc = 0x451417; continue;
 }
 0x451417 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  if cpu.zf { pc = 0x45144c; continue; }
  pc = 0x451423; continue;
 }
 0x451423 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x451430); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x45144c; continue; }
  pc = 0x451435; continue;
 }
 0x451435 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  cpu.push(0x451447); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x451479; continue; }
  pc = 0x45144c; continue;
 }
 0x45144c => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) | 0x10u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x451479 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) | 0x2u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x451491; continue;
 }
 0x451486 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) | 0x8u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x451491; continue;
 }
 0x451491 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  cpu.push(0x4514a7); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x451567; continue; }
  pc = 0x4514b0; continue;
 }
 0x4514b0 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = 0x200u32; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if cpu.zf { pc = 0x4514f7; continue; }
  pc = 0x4514ca; continue;
 }
 0x4514ca => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  cpu.push(0x4514d7); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x4514f7; continue; }
  pc = 0x4514dc; continue;
 }
 0x4514dc => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  cpu.push(0x4514ee); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x45155c; continue; }
  pc = 0x4514f7; continue;
 }
 0x4514f7 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  if cpu.zf { pc = 0x45152c; continue; }
  pc = 0x451503; continue;
 }
 0x451503 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  cpu.push(0x451510); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x45152c; continue; }
  pc = 0x451515; continue;
 }
 0x451515 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  cpu.push(0x451527); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x45154f; continue; }
  pc = 0x45152c; continue;
 }
 0x45152c => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) | 0x10u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x451567; continue;
 }
 0x45154f => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) | 0x2u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x451567; continue;
 }
 0x45155c => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) | 0x8u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x451567; continue;
 }
 0x451567 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x451573 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00451580(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x451580); }
 let mut pc: u32 = 0x451580;
 loop { match pc {
 0x451580 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub32(cpu.esi, cpu.ecx); }
  if cpu.zf { pc = 0x451698; continue; }
  pc = 0x451596; continue;
 }
 0x451596 => {
  { cpu.sub32(cpu.ecx, 0xffffffffu32); }
  if cpu.zf { pc = 0x451776; continue; }
  pc = 0x45159f; continue;
 }
 0x45159f => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  cpu.push(0x4515a8); f_00429a0c(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.sub32(cpu.edi, 0xffffffffu32); }
  if cpu.zf { pc = 0x4515f1; continue; }
  pc = 0x4515af; continue;
 }
 0x4515af => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  cpu.push(0x4515b6); f_0042c584(cpu);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x4515c9; continue; }
  pc = 0x4515bb; continue;
 }
 0x4515bb => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  cpu.push(0x4515c4); f_0042a748(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x451601; continue;
 }
 0x4515c9 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  cpu.push(0x4515d0); f_0042c5c0(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  cpu.push(0x4515da); f_0042c608(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  cpu.push(0x4515e6); f_0042a660(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0xc4u32.wrapping_add(cpu.ebx), v); }
  pc = 0x451601; continue;
 }
 0x4515f1 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x4515fe); f_0042a660(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x451601; continue;
 }
 0x451601 => {
  { cpu.sub32(cpu.r32(0x8cu32.wrapping_add(cpu.ebx)), 0x3u32); }
  if !cpu.zf { pc = 0x45161e; continue; }
  pc = 0x45160a; continue;
 }
 0x45160a => {
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x451617); f_0042a660(cpu);
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if cpu.zf { pc = 0x451660; continue; }
  pc = 0x45161e; continue;
 }
 0x45161e => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x451743; continue; }
  pc = 0x451629; continue;
 }
 0x451629 => {
  { let v: u32 = cpu.r32(0x90u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x45163a); f_0045a678(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x451651); f_004506cc(cpu);
  { let v: u32 = 0x1u32; cpu.w32(0x8cu32.wrapping_add(cpu.ebx), v); }
  pc = 0x451737; continue;
 }
 0x451660 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x451737; continue; }
  pc = 0x451668; continue;
 }
 0x451668 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  cpu.push(0x45166f); f_0042c5c0(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  cpu.push(0x451678); f_0042c608(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x45168d); f_004506cc(cpu);
  { let v: u32 = cpu.edi; cpu.w32(0xc4u32.wrapping_add(cpu.ebx), v); }
  pc = 0x451737; continue;
 }
 0x451698 => {
  { let v: u32 = cpu.r32(0x94u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x90u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if cpu.zf { pc = 0x451716; continue; }
  pc = 0x4516ac; continue;
 }
 0x4516ac => {
  { cpu.sub32(cpu.edx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x4516e8; continue; }
  pc = 0x4516b0; continue;
 }
 0x4516b0 => {
  { cpu.sub32(cpu.edx, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x451737; continue; }
  pc = 0x4516b8; continue;
 }
 0x4516b8 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x4516c2); f_0045a678(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x4516d9); f_004506cc(cpu);
  { let v: u32 = 0x2u32; cpu.w32(0x8cu32.wrapping_add(cpu.ebx), v); }
  pc = 0x451737; continue;
 }
 0x4516e8 => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x4516f3); f_0045a678(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x45170a); f_004506cc(cpu);
  { let v: u32 = 0x1u32; cpu.w32(0x8cu32.wrapping_add(cpu.ebx), v); }
  pc = 0x451737; continue;
 }
 0x451716 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x45172d); f_004506cc(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x80u32.wrapping_add(cpu.ebx), v); }
  pc = 0x451737; continue;
 }
 0x451737 => {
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
 0x451743 => {
  { let v: u32 = cpu.r32(0x90u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x451753); f_0045a678(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x45176a); f_004506cc(cpu);
  { let v: u32 = 0x2u32; cpu.w32(0x8cu32.wrapping_add(cpu.ebx), v); }
  cpu.poll(); pc = 0x451737; continue;
 }
 0x451776 => {
  { let v = 0x4b6u32; cpu.push(v); }
  { let v = 0x47d074u32; cpu.push(v); }
  cpu.push(0x451785); f_00442884(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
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
pub fn f_00451794(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x451794); }
 let mut pc: u32 = 0x451794;
 loop { match pc {
 0x451794 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x5c2690u32); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.zf { pc = 0x4517bd; continue; }
  pc = 0x4517b2; continue;
 }
 0x4517b2 => {
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  pc = 0x4517ef; continue;
 }
 0x4517bd => {
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5c2694u32); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if cpu.zf { pc = 0x4517d2; continue; }
  pc = 0x4517ca; continue;
 }
 0x4517ca => {
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  pc = 0x4517ef; continue;
 }
 0x4517d2 => {
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x5c2698u32); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ecx); }
  if cpu.zf { pc = 0x4517e4; continue; }
  pc = 0x4517df; continue;
 }
 0x4517df => {
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  pc = 0x4517ef; continue;
 }
 0x4517e4 => {
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x5c269cu32), cpu.esi); }
  if cpu.zf { pc = 0x451810; continue; }
  pc = 0x4517ef; continue;
 }
 0x4517ef => {
  { let v: u32 = cpu.eax; cpu.w32(0x5c2690u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x5c2694u32, v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x5c2698u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x5c26a0u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0x5c269cu32, v); }
  pc = 0x45183a; continue;
 }
 0x451810 => {
  { let v: u32 = cpu.r32(0x5c26a0u32); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { cpu.sub32(cpu.edx, 0x4u32); }
  { let v: u32 = cpu.ecx; cpu.w32(0x5c26a0u32, v); }
  if !cpu.zf { pc = 0x45183a; continue; }
  pc = 0x451828; continue;
 }
 0x451828 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x45182f); f_00450274(cpu);
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5c26a0u32, v); }
  pc = 0x45183a; continue;
 }
 0x45183a => {
  { let v: u32 = 0xffffffffu32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x60u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x5cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x451850); f_004649b7(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0x6u32); }
  if (cpu.sf == cpu.of) { pc = 0x451875; continue; }
  pc = 0x451858; continue;
 }
 0x451858 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x451869); f_004649b7(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (cpu.sf != cpu.of) { pc = 0x45190c; continue; }
  pc = 0x451875; continue;
 }
 0x451875 => {
  { cpu.sub32(cpu.r32(0x64u32.wrapping_add(cpu.ebx)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x4518db; continue; }
  pc = 0x45187f; continue;
 }
 0x45187f => {
  { cpu.sub32(cpu.r32(0x68u32.wrapping_add(cpu.ebx)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x4518db; continue; }
  pc = 0x451889; continue;
 }
 0x451889 => {
  { cpu.sub32(cpu.r32(0x70u32.wrapping_add(cpu.ebx)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x451899; continue; }
  pc = 0x45188f; continue;
 }
 0x45188f => {
  { cpu.sub32(cpu.r32(0x74u32.wrapping_add(cpu.ebx)), 0xffffffffu32); }
  if cpu.zf { pc = 0x4518e2; continue; }
  pc = 0x451899; continue;
 }
 0x451899 => {
  { cpu.sub32(cpu.r32(0xa0u32.wrapping_add(cpu.ebx)), 0x1u32); }
  if cpu.zf { pc = 0x4518bf; continue; }
  pc = 0x4518a2; continue;
 }
 0x4518a2 => {
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0x20u32.wrapping_add(cpu.ebx); cpu.edi = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebx); cpu.esi = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x4518b8); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x4518ee; continue; }
  pc = 0x4518bd; continue;
 }
 0x4518bd => {
  pc = 0x4518c5; continue;
 }
 0x4518bf => {
  { let v: u32 = 0x20u32.wrapping_add(cpu.ebx); cpu.edi = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebx); cpu.esi = v; }
  pc = 0x4518c5; continue;
 }
 0x4518c5 => {
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x4518d2); f_00450468(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x4518d9); f_004506fc(cpu);
  pc = 0x4518e2; continue;
 }
 0x4518db => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x4518e2); f_004506fc(cpu);
  pc = 0x4518e2; continue;
 }
 0x4518e2 => {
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
 0x4518ee => {
  { let v = 0x526u32; cpu.push(v); }
  { let v = 0x47d074u32; cpu.push(v); }
  cpu.push(0x4518fd); f_00442884(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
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
 0x45190c => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x451913); f_00450274(cpu);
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
pub fn f_00451920(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x451920); }
 let mut pc: u32 = 0x451920;
 loop { match pc {
 0x451920 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x20u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0xc4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x451943; continue; }
  pc = 0x45193b; continue;
 }
 0x45193b => {
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.zf { pc = 0x451d1e; continue; }
  pc = 0x451943; continue;
 }
 0x451943 => {
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  { let v: u32 = cpu.eax; cpu.w32(0xc4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x7cu32.wrapping_add(cpu.ebx), v); }
  if cpu.zf { pc = 0x451cff; continue; }
  pc = 0x451960; continue;
 }
 0x451960 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x451967); f_0042c584(cpu);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x4519e3; continue; }
  pc = 0x451970; continue;
 }
 0x451970 => {
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x88u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8cu32.wrapping_add(cpu.ebx), v); }
  { cpu.sub32(cpu.r32(0xa0u32.wrapping_add(cpu.ebx)), 0x1u32); }
  if cpu.zf { pc = 0x4519a5; continue; }
  pc = 0x45198c; continue;
 }
 0x45198c => {
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x45199c); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x451c38; continue; }
  pc = 0x4519a5; continue;
 }
 0x4519a5 => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x4519b2); f_0042c6d8(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x451c7b; continue; }
  pc = 0x4519ba; continue;
 }
 0x4519ba => {
  { cpu.sub32(cpu.esi, cpu.r32(0x58u32.wrapping_add(cpu.ebx))); }
  if cpu.zf { pc = 0x451c6f; continue; }
  pc = 0x4519c3; continue;
 }
 0x4519c3 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x58u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xc0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x451c56; continue; }
  pc = 0x4519d7; continue;
 }
 0x4519d7 => {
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
 0x4519e3 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  cpu.push(0x4519ef); f_0042a660(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  { let v: u32 = 0xffffffffu32; cpu.edi = v; }
  if cpu.zf { pc = 0x451a7f; continue; }
  pc = 0x451a07; continue;
 }
 0x451a07 => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x451a70; continue; }
  pc = 0x451a15; continue;
 }
 0x451a15 => {
  { cpu.sub32(cpu.edx, 0xffffffffu32); }
  if cpu.zf { pc = 0x451ca5; continue; }
  pc = 0x451a1e; continue;
 }
 0x451a1e => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x451a25); f_00429a0c(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.sub32(cpu.edi, 0xffffffffu32); }
  if cpu.zf { pc = 0x451c87; continue; }
  pc = 0x451a30; continue;
 }
 0x451a30 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  cpu.push(0x451a37); f_0042c584(cpu);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x451a49; continue; }
  pc = 0x451a3c; continue;
 }
 0x451a3c => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  cpu.push(0x451a45); f_0042a748(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x451a7f; continue;
 }
 0x451a49 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  cpu.push(0x451a50); f_0042c5c0(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  cpu.push(0x451a5a); f_0042c608(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  cpu.push(0x451a66); f_0042a660(cpu);
  { let v: u32 = cpu.edi; cpu.w32(0xc4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x451a7f; continue;
 }
 0x451a70 => {
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x451a7d); f_0042a660(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x451a7f; continue;
 }
 0x451a7f => {
  { cpu.sub32(cpu.edi, 0xffffffffu32); }
  if cpu.zf { pc = 0x451ac6; continue; }
  pc = 0x451a88; continue;
 }
 0x451a88 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x451a8f); f_0042c8f4(cpu);
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x451ac6; continue; }
  pc = 0x451a94; continue;
 }
 0x451a94 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x451aa1); f_0045a678(cpu);
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x451aad); f_0045a678(cpu);
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if !cpu.zf { pc = 0x451ac6; continue; }
  pc = 0x451ab7; continue;
 }
 0x451ab7 => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if !cpu.zf { pc = 0x451ac6; continue; }
  pc = 0x451ac1; continue;
 }
 0x451ac1 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x451ac6; continue;
 }
 0x451ac6 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if cpu.zf { pc = 0x451be3; continue; }
  pc = 0x451ad1; continue;
 }
 0x451ad1 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = 0x4u32; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x80u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x88u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x451af9; continue; }
  pc = 0x451af4; continue;
 }
 0x451af4 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x451afd; continue;
 }
 0x451af9 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  pc = 0x451afd; continue;
 }
 0x451afd => {
  { let v: u32 = cpu.eax; cpu.w32(0x90u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x94u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if !cpu.zf { pc = 0x451b16; continue; }
  pc = 0x451b0d; continue;
 }
 0x451b0d => {
  { cpu.sub32(cpu.esi, cpu.r32(0x78u32.wrapping_add(cpu.ebx))); }
  if cpu.zf { pc = 0x451b9b; continue; }
  pc = 0x451b16; continue;
 }
 0x451b16 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x451b23); f_0045a678(cpu);
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x451b34); f_004649b7(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0x6u32); }
  if (cpu.sf == cpu.of) { pc = 0x451b55; continue; }
  pc = 0x451b3c; continue;
 }
 0x451b3c => {
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x451b4d); f_004649b7(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (cpu.sf != cpu.of) { pc = 0x451b7e; continue; }
  pc = 0x451b55; continue;
 }
 0x451b55 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x451b62); f_0045a678(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x451b79); f_004506cc(cpu);
  pc = 0x451c2c; continue;
 }
 0x451b7e => {
  { let v: u32 = 0x4u32; cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x88u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x451b96); f_004506fc(cpu);
  pc = 0x451c2c; continue;
 }
 0x451b9b => {
  { cpu.sub32(cpu.r32(0xa0u32.wrapping_add(cpu.ebx)), 0x1u32); }
  if cpu.zf { pc = 0x451bbd; continue; }
  pc = 0x451ba4; continue;
 }
 0x451ba4 => {
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x451bb4); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x451cc3; continue; }
  pc = 0x451bbd; continue;
 }
 0x451bbd => {
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x451bca); f_00450468(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x451be1); f_004506cc(cpu);
  pc = 0x451c2c; continue;
 }
 0x451be3 => {
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x88u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8cu32.wrapping_add(cpu.ebx), v); }
  { cpu.sub32(cpu.r32(0xa0u32.wrapping_add(cpu.ebx)), 0x1u32); }
  if cpu.zf { pc = 0x451c18; continue; }
  pc = 0x451bff; continue;
 }
 0x451bff => {
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x451c0f); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x451ce1; continue; }
  pc = 0x451c18; continue;
 }
 0x451c18 => {
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x451c25); f_00450468(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x451c2c); f_004506fc(cpu);
  pc = 0x451c2c; continue;
 }
 0x451c2c => {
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
 0x451c38 => {
  { let v = 0x5b0u32; cpu.push(v); }
  { let v = 0x47d074u32; cpu.push(v); }
  cpu.push(0x451c47); f_00442884(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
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
 0x451c56 => {
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x451c63); f_00450468(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x451c6a); f_004506fc(cpu);
  cpu.poll(); pc = 0x4519d7; continue;
 }
 0x451c6f => {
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
 0x451c7b => {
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
 0x451c87 => {
  { let v = 0x568u32; cpu.push(v); }
  { let v = 0x47d074u32; cpu.push(v); }
  cpu.push(0x451c96); f_00442884(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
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
 0x451ca5 => {
  { let v = 0x566u32; cpu.push(v); }
  { let v = 0x47d074u32; cpu.push(v); }
  cpu.push(0x451cb4); f_00442884(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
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
 0x451cc3 => {
  { let v = 0x593u32; cpu.push(v); }
  { let v = 0x47d074u32; cpu.push(v); }
  cpu.push(0x451cd2); f_00442884(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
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
 0x451ce1 => {
  { let v = 0x586u32; cpu.push(v); }
  { let v = 0x47d074u32; cpu.push(v); }
  cpu.push(0x451cf0); f_00442884(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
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
 0x451cff => {
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x88u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8cu32.wrapping_add(cpu.ebx), v); }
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
 0x451d1e => {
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
pub fn f_00451d2c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x451d2c); }
 let mut pc: u32 = 0x451d2c;
 loop { match pc {
 0x451d2c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x50u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x5c26c4u32); cpu.eax = v; }
  { let v: u32 = 0xffffffb0u32.wrapping_add(cpu.ebp); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x5c26c4u32, v); }
  { cpu.sub32(cpu.eax, 0x6u32); }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf != cpu.of) { pc = 0x451d67; continue; }
  pc = 0x451d55; continue;
 }
 0x451d55 => {
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.ebx), v); }
  pc = 0x451d67; continue;
 }
 0x451d67 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c26a4u32); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if !cpu.zf { pc = 0x451dde; continue; }
  pc = 0x451d78; continue;
 }
 0x451d78 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c26a8u32); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if !cpu.zf { pc = 0x451dd6; continue; }
  pc = 0x451d89; continue;
 }
 0x451d89 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x5c26acu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x451dd1; continue; }
  pc = 0x451d99; continue;
 }
 0x451d99 => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5c26b0u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if !cpu.zf { pc = 0x451dcc; continue; }
  pc = 0x451da5; continue;
 }
 0x451da5 => {
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c26b4u32); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if !cpu.zf { pc = 0x451dc7; continue; }
  pc = 0x451db2; continue;
 }
 0x451db2 => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c26b8u32); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if !cpu.zf { pc = 0x451de4; continue; }
  pc = 0x451dbf; continue;
 }
 0x451dbf => {
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x451f0b; continue;
 }
 0x451dc7 => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  pc = 0x451de4; continue;
 }
 0x451dcc => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  pc = 0x451de4; continue;
 }
 0x451dd1 => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  pc = 0x451de4; continue;
 }
 0x451dd6 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  pc = 0x451de4; continue;
 }
 0x451dde => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  pc = 0x451de4; continue;
 }
 0x451de4 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.ecx); cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5c26c4u32, v); }
  { let v: u32 = 0x37u32; cpu.eax = v; }
  cpu.push(0x451dfa); f_0045e708(cpu);
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = 0x37u32; cpu.eax = v; }
  cpu.push(0x451e17); f_0045e708(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x451e38; continue; }
  pc = 0x451e24; continue;
 }
 0x451e24 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x451e38; continue; }
  pc = 0x451e28; continue;
 }
 0x451e28 => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  pc = 0x451e38; continue;
 }
 0x451e38 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x451e44; continue; }
  pc = 0x451e3c; continue;
 }
 0x451e3c => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x4524a8; continue; }
  pc = 0x451e44; continue;
 }
 0x451e44 => {
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.imul2_32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.imul2_32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffc0u32.wrapping_add(cpu.ebp), v); }
  { let v = (cpu.r32(0xffffffc0u32.wrapping_add(cpu.ebp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(0).sqrt(); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf80(0xffffffe4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  cpu.push(0x451e65); f_0045e708(cpu);
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffc0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  { let v = (cpu.r32(0xffffffc0u32.wrapping_add(cpu.ebp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.rf80(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(1) / cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.fpu_control; cpu.w16(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax | 0xc00u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffc8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.fpu_control = cpu.r16(0xffffffc8u32.wrapping_add(cpu.ebp)); }
  { let v = cpu.fi32(cpu.st(0)); cpu.w32(0x5c26bcu32, v); cpu.fpop(); }
  { cpu.fpu_control = cpu.r16(0xffffffd0u32.wrapping_add(cpu.ebp)); }
  cpu.push(0x451ea1); f_0045e708(cpu);
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffc0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = (cpu.r32(0xffffffc0u32.wrapping_add(cpu.ebp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.rf80(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(1) / cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v: u32 = cpu.eax; cpu.w32(0x5c26b8u32, v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x5c26a4u32, v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x5c26a8u32, v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x5c26acu32, v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5c26b0u32, v); }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x5c26b4u32, v); }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.fpu_control; cpu.w16(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax | 0xc00u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffc8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.fpu_control = cpu.r16(0xffffffc8u32.wrapping_add(cpu.ebp)); }
  { let v = cpu.fi32(cpu.st(0)); cpu.w32(0x5c26c0u32, v); cpu.fpop(); }
  { cpu.fpu_control = cpu.r16(0xffffffd0u32.wrapping_add(cpu.ebp)); }
  pc = 0x451f0b; continue;
 }
 0x451f0b => {
  { let v: u32 = cpu.r32(0x5c26bcu32); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x451f36; continue; }
  pc = 0x451f15; continue;
 }
 0x451f15 => {
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = cpu.sub32(cpu.esi, cpu.ecx); cpu.esi = v; }
  if cpu.zf { pc = 0x451f36; continue; }
  pc = 0x451f1b; continue;
 }
 0x451f1b => {
  { cpu.sub32(cpu.esi, 0x0u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x451f2c; continue; }
  pc = 0x451f20; continue;
 }
 0x451f20 => {
  { let v: u32 = 0xffffffffu32; cpu.w32(0x5c26bcu32, v); }
  pc = 0x451f36; continue;
 }
 0x451f2c => {
  { let v: u32 = 0x1u32; cpu.w32(0x5c26bcu32, v); }
  pc = 0x451f36; continue;
 }
 0x451f36 => {
  { let v: u32 = cpu.r32(0x5c26c0u32); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x451f64; continue; }
  pc = 0x451f40; continue;
 }
 0x451f40 => {
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.sub32(cpu.esi, cpu.edi); cpu.esi = v; }
  if cpu.zf { pc = 0x451f64; continue; }
  pc = 0x451f49; continue;
 }
 0x451f49 => {
  { cpu.sub32(cpu.esi, 0x0u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x451f5a; continue; }
  pc = 0x451f4e; continue;
 }
 0x451f4e => {
  { let v: u32 = 0xffffffffu32; cpu.w32(0x5c26c0u32, v); }
  pc = 0x451f64; continue;
 }
 0x451f5a => {
  { let v: u32 = 0x1u32; cpu.w32(0x5c26c0u32, v); }
  pc = 0x451f64; continue;
 }
 0x451f64 => {
  { cpu.sub32(cpu.edx, cpu.ecx); }
  if !cpu.zf { pc = 0x451f71; continue; }
  pc = 0x451f68; continue;
 }
 0x451f68 => {
  { cpu.sub32(cpu.eax, cpu.r32(0x40u32.wrapping_add(cpu.ebx))); }
  if cpu.zf { pc = 0x4524ee; continue; }
  pc = 0x451f71; continue;
 }
 0x451f71 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffb0u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x451fa1; continue;
 }
 0x451fa1 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x5c26c0u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5c26bcu32); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi.wrapping_add(cpu.edx); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  cpu.push(0x451fbb); f_004649b7(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x451fc6); f_004649b7(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x451fd8; continue; }
  pc = 0x451fd0; continue;
 }
 0x451fd0 => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.eax); cpu.esi = v; }
  pc = 0x451fd8; continue;
 }
 0x451fd8 => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x451fe9); f_004649b7(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x451ff4); f_004649b7(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x452003; continue; }
  pc = 0x451ffe; continue;
 }
 0x451ffe => {
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  pc = 0x45200b; continue;
 }
 0x452003 => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  pc = 0x45200b; continue;
 }
 0x45200b => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  cpu.push(0x45202f); f_0040728c(cpu);
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffb0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  if !cpu.zf { pc = 0x452063; continue; }
  pc = 0x45204d; continue;
 }
 0x45204d => {
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.sub32(cpu.r32(0x3cu32.wrapping_add(cpu.ebx)), cpu.edx); }
  if !cpu.zf { pc = 0x452063; continue; }
  pc = 0x452055; continue;
 }
 0x452055 => {
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edi); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0x34u32.wrapping_add(cpu.ebx))); }
  if cpu.zf { pc = 0x4520a4; continue; }
  pc = 0x452063; continue;
 }
 0x452063 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.edx, 0x6u32); }
  if (cpu.sf != cpu.of) { pc = 0x452084; continue; }
  pc = 0x45206f; continue;
 }
 0x45206f => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x28u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x452084; continue;
 }
 0x452084 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0xau32); }
  if (cpu.sf == cpu.of) { pc = 0x4520a4; continue; }
  pc = 0x45208c; continue;
 }
 0x45208c => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0x50u32.wrapping_add(cpu.ebx))); }
  if !cpu.zf { pc = 0x4520a4; continue; }
  pc = 0x452096; continue;
 }
 0x452096 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0x54u32.wrapping_add(cpu.ebx))); }
  if cpu.zf { cpu.poll(); pc = 0x451fa1; continue; }
  pc = 0x4520a4; continue;
 }
 0x4520a4 => {
  { let v: u32 = cpu.r32(0x9cu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x45246d; continue; }
  pc = 0x4520b2; continue;
 }
 0x4520b2 => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x45246d; continue; }
  pc = 0x4520c0; continue;
 }
 0x4520c0 => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  cpu.push(0x4520d4); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x45228e; continue; }
  pc = 0x4520dd; continue;
 }
 0x4520dd => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x100u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4520ef); f_004649b7(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x4520fa); f_004649b7(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4521cd; continue; }
  pc = 0x452108; continue;
 }
 0x452108 => {
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.edx); cpu.edx = v; }
  cpu.push(0x452125); f_0040728c(cpu);
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffb0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.edx))); }
  if cpu.zf { pc = 0x45214c; continue; }
  pc = 0x45212f; continue;
 }
 0x45212f => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); }
  if cpu.zf { pc = 0x45214c; continue; }
  pc = 0x452139; continue;
 }
 0x452139 => {
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x452143); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x4521b6; continue; }
  pc = 0x45214c; continue;
 }
 0x45214c => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  cpu.push(0x452169); f_0040728c(cpu);
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffb0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.edx))); }
  if cpu.zf { pc = 0x45218c; continue; }
  pc = 0x452173; continue;
 }
 0x452173 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); }
  if cpu.zf { pc = 0x45218c; continue; }
  pc = 0x45217d; continue;
 }
 0x45217d => {
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x452187); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x45219f; continue; }
  pc = 0x45218c; continue;
 }
 0x45218c => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) | 0x10u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  {  }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45219f => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffb0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x45228e; continue;
 }
 0x4521b6 => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffb0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x45228e; continue;
 }
 0x4521cd => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  cpu.push(0x4521ee); f_0040728c(cpu);
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffb0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.edx))); }
  if cpu.zf { pc = 0x452215; continue; }
  pc = 0x4521f8; continue;
 }
 0x4521f8 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); }
  if cpu.zf { pc = 0x452215; continue; }
  pc = 0x452202; continue;
 }
 0x452202 => {
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x45220c); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x45227c; continue; }
  pc = 0x452215; continue;
 }
 0x452215 => {
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.edx); cpu.edx = v; }
  cpu.push(0x452232); f_0040728c(cpu);
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffb0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.edx))); }
  if cpu.zf { pc = 0x452255; continue; }
  pc = 0x45223c; continue;
 }
 0x45223c => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); }
  if cpu.zf { pc = 0x452255; continue; }
  pc = 0x452246; continue;
 }
 0x452246 => {
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x452250); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x452268; continue; }
  pc = 0x452255; continue;
 }
 0x452255 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) | 0x10u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  {  }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x452268 => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffb0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x45228e; continue;
 }
 0x45227c => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffb0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x45228e; continue;
 }
 0x45228e => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  cpu.push(0x4522a2); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x45256d; continue; }
  pc = 0x4522ab; continue;
 }
 0x4522ab => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x200u32; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x4522c2); f_004649b7(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x4522cd); f_004649b7(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x4523a6; continue; }
  pc = 0x4522db; continue;
 }
 0x4522db => {
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.edx); cpu.edx = v; }
  cpu.push(0x4522f8); f_0040728c(cpu);
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffb0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.edx))); }
  if cpu.zf { pc = 0x45231f; continue; }
  pc = 0x452302; continue;
 }
 0x452302 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); }
  if cpu.zf { pc = 0x45231f; continue; }
  pc = 0x45230c; continue;
 }
 0x45230c => {
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  cpu.push(0x452316); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x45238c; continue; }
  pc = 0x45231f; continue;
 }
 0x45231f => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  cpu.push(0x45233c); f_0040728c(cpu);
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffb0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.edx))); }
  if cpu.zf { pc = 0x45235f; continue; }
  pc = 0x452346; continue;
 }
 0x452346 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); }
  if cpu.zf { pc = 0x45235f; continue; }
  pc = 0x452350; continue;
 }
 0x452350 => {
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  cpu.push(0x45235a); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x452372; continue; }
  pc = 0x45235f; continue;
 }
 0x45235f => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) | 0x10u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  {  }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x452372 => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffb0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  pc = 0x45246d; continue;
 }
 0x45238c => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffb0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  pc = 0x45246d; continue;
 }
 0x4523a6 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  cpu.push(0x4523c7); f_0040728c(cpu);
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffb0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.edx))); }
  if cpu.zf { pc = 0x4523ee; continue; }
  pc = 0x4523d1; continue;
 }
 0x4523d1 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); }
  if cpu.zf { pc = 0x4523ee; continue; }
  pc = 0x4523db; continue;
 }
 0x4523db => {
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  cpu.push(0x4523e5); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x452458; continue; }
  pc = 0x4523ee; continue;
 }
 0x4523ee => {
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.edx); cpu.edx = v; }
  cpu.push(0x45240b); f_0040728c(cpu);
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffb0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.edx))); }
  if cpu.zf { pc = 0x45242e; continue; }
  pc = 0x452415; continue;
 }
 0x452415 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); }
  if cpu.zf { pc = 0x45242e; continue; }
  pc = 0x45241f; continue;
 }
 0x45241f => {
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  cpu.push(0x452429); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x452441; continue; }
  pc = 0x45242e; continue;
 }
 0x45242e => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) | 0x10u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  {  }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x452441 => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffb0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  pc = 0x45246d; continue;
 }
 0x452458 => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffb0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  pc = 0x45246d; continue;
 }
 0x45246d => {
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x5c26d0u32, v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5c26d4u32, v); }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.ebx); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x5c26d8u32, v); }
  { let v: u32 = cpu.r32(0xffffffb0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5c26c8u32, v); }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5c26ccu32, v); }
  {  }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4524a8 => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c26d0u32, v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c26d4u32, v); }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c26d8u32, v); }
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c26c8u32, v); }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x5c26ccu32, v); }
  {  }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4524ee => {
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = 0xffffffffu32; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.esi | 0x1u32; cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi | 0x4u32; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.neg32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x452527); f_0040728c(cpu);
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffb0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c26d0u32, v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c26d4u32, v); }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x5c26d8u32, v); }
  { let v: u32 = cpu.r32(0xffffffb0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c26c8u32, v); }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c26ccu32, v); }
  {  }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45256d => {
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.poll(); pc = 0x45246d; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00452578(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x452578); }
 let mut pc: u32 = 0x452578;
 loop { match pc {
 0x452578 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x5c26c8u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  if !cpu.zf { pc = 0x452598; continue; }
  pc = 0x452590; continue;
 }
 0x452590 => {
  { cpu.sub32(cpu.eax, cpu.r32(0x5c26ccu32)); }
  if cpu.zf { pc = 0x4525a4; continue; }
  pc = 0x452598; continue;
 }
 0x452598 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4525a4 => {
  { let v: u32 = cpu.r32(0x5c26d0u32); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x5c26d4u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x5c26d8u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004525d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4525d0); }
 let mut pc: u32 = 0x4525d0;
 loop { match pc {
 0x4525d0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x38u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u8 = ((cpu.ebx >> 8) as u8) ^ ((cpu.ebx >> 8) as u8); cpu.ebx = (cpu.ebx & 0xffff00ff) | ((v as u32) << 8); }
  { cpu.sub32(cpu.r32(0x5cu32.wrapping_add(cpu.esi)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x4525f1; continue; }
  pc = 0x4525e7; continue;
 }
 0x4525e7 => {
  { cpu.sub32(cpu.r32(0x60u32.wrapping_add(cpu.esi)), 0xffffffffu32); }
  if cpu.zf { pc = 0x45282c; continue; }
  pc = 0x4525f1; continue;
 }
 0x4525f1 => {
  { let v: u32 = cpu.r32(0xacu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x452802; continue; }
  pc = 0x4525ff; continue;
 }
 0x4525ff => {
  { let v: u32 = cpu.esp.wrapping_add(0xffffffe4u32); cpu.esp = v; }
  { let v: u32 = 0xffffffd4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xffffffccu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x5cu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x60u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x50u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x5cu32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x452661); f_00451d2c(cpu);
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if cpu.zf { pc = 0x452673; continue; }
  pc = 0x45266b; continue;
 }
 0x45266b => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.edx = v; }
  pc = 0x4526ed; continue;
 }
 0x452673 => {
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  if !cpu.zf { pc = 0x4526ed; continue; }
  pc = 0x452681; continue;
 }
 0x452681 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5cu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x60u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffe4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x4526d0); f_00451d2c(cpu);
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if cpu.zf { pc = 0x4526df; continue; }
  pc = 0x4526da; continue;
 }
 0x4526da => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.edx = v; }
  pc = 0x4526ed; continue;
 }
 0x4526df => {
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  if cpu.zf { pc = 0x4527eb; continue; }
  pc = 0x4526ed; continue;
 }
 0x4526ed => {
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x4526f7); f_0045a39c(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x45272f; continue; }
  pc = 0x4526fe; continue;
 }
 0x4526fe => {
  { let v: u32 = cpu.r32(0x9cu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x452723; continue; }
  pc = 0x452708; continue;
 }
 0x452708 => {
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x452740; continue; }
  pc = 0x45270f; continue;
 }
 0x45270f => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  cpu.push(0x45271a); f_0045a2b0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x452740; continue; }
  pc = 0x45271e; continue;
 }
 0x45271e => {
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esi)); cpu.edi = v; }
  pc = 0x452740; continue;
 }
 0x452723 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = 0x1u8; cpu.ebx = (cpu.ebx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u32 = cpu.eax; cpu.w32(0x9cu32.wrapping_add(cpu.esi), v); }
  pc = 0x452740; continue;
 }
 0x45272f => {
  { let v: u32 = cpu.r32(0x9cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4527c9; continue; }
  pc = 0x45273d; continue;
 }
 0x45273d => {
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esi)); cpu.edi = v; }
  pc = 0x452740; continue;
 }
 0x452740 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x452753); f_0044a060(cpu);
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x452764); f_004649b7(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0x6u32); }
  if (cpu.sf == cpu.of) { pc = 0x452785; continue; }
  pc = 0x45276c; continue;
 }
 0x45276c => {
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x45277d); f_004649b7(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (cpu.sf != cpu.of) { pc = 0x4527b0; continue; }
  pc = 0x452785; continue;
 }
 0x452785 => {
  { cpu.sub32(cpu.edi, cpu.r32(0x7cu32.wrapping_add(cpu.esi))); }
  if !cpu.zf { pc = 0x45278f; continue; }
  pc = 0x45278a; continue;
 }
 0x45278a => {
  { cpu.sub8(((cpu.ebx >> 8) as u8), 0x1u8); }
  if !cpu.zf { pc = 0x4527a4; continue; }
  pc = 0x45278f; continue;
 }
 0x45278f => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  cpu.push(0x4527a4); f_00451920(cpu);
  pc = 0x4527a4; continue;
 }
 0x4527a4 => {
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
 0x4527b0 => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x4527bd); f_00451794(cpu);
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
 0x4527c9 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x4527df); f_0044a060(cpu);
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
 0x4527eb => {
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x4527f6); f_00451794(cpu);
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
 0x452802 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x452809); f_00450274(cpu);
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xacu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xb0u32.wrapping_add(cpu.esi))); cpu.w32(0xb0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x452820); f_0044a4c0(cpu);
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
 0x45282c => {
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
pub fn f_00452838(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x452838); }
 let mut pc: u32 = 0x452838;
 loop { match pc {
 0x452838 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  cpu.push(0x45284e); f_004525d0(cpu);
  { cpu.sub32(cpu.r32(0x5cu32.wrapping_add(cpu.ebx)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x45285a; continue; }
  pc = 0x452854; continue;
 }
 0x452854 => {
  { cpu.sub32(cpu.r32(0x60u32.wrapping_add(cpu.ebx)), 0xffffffffu32); }
  if cpu.zf { pc = 0x45286b; continue; }
  pc = 0x45285a; continue;
 }
 0x45285a => {
  { cpu.sub32(cpu.esi, cpu.r32(0x50u32.wrapping_add(cpu.ebx))); }
  if !cpu.zf { pc = 0x45286b; continue; }
  pc = 0x45285f; continue;
 }
 0x45285f => {
  { cpu.sub32(cpu.edi, cpu.r32(0x54u32.wrapping_add(cpu.ebx))); }
  if !cpu.zf { pc = 0x45286b; continue; }
  pc = 0x452864; continue;
 }
 0x452864 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x45286b); f_004525d0(cpu);
  pc = 0x45286b; continue;
 }
 0x45286b => {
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
pub fn f_00452880(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x452880); }
 let mut pc: u32 = 0x452880;
 loop { match pc {
 0x452880 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { cpu.sub32(cpu.eax, 0x0u32); }
  if (cpu.sf != cpu.of) { pc = 0x45288f; continue; }
  pc = 0x45288a; continue;
 }
 0x45288a => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.sf != cpu.of) { pc = 0x4528aa; continue; }
  pc = 0x45288f; continue;
 }
 0x45288f => {
  { let v = 0x2du32; cpu.push(v); }
  { let v = 0x47d0c0u32; cpu.push(v); }
  cpu.push(0x45289b); f_00442884(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4528aa => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 2u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = 0x5c2700u32.wrapping_add(cpu.eax); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x4528c4); f_00449e20(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4528d4; continue; }
  pc = 0x4528c8; continue;
 }
 0x4528c8 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4528d4 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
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
pub fn f_004528e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4528e0); }
 let mut pc: u32 = 0x4528e0;
 loop { match pc {
 0x4528e0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x4528ee); f_00452be0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4528fb; continue; }
  pc = 0x4528f2; continue;
 }
 0x4528f2 => {
  { cpu.sub32(cpu.r32(0xa0u32.wrapping_add(cpu.ebx)), 0x1u32); }
  if cpu.zf { pc = 0x452909; continue; }
  pc = 0x4528fb; continue;
 }
 0x4528fb => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x4528fd; continue;
 }
 0x4528fd => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x452909 => {
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.poll(); pc = 0x4528fd; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00452910(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x452910); }
 let mut pc: u32 = 0x452910;
 loop { match pc {
 0x452910 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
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
pub fn f_00452920(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x452920); }
 let mut pc: u32 = 0x452920;
 loop { match pc {
 0x452920 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xa4u32.wrapping_add(cpu.eax), v); }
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
pub fn f_00452934(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x452934); }
 let mut pc: u32 = 0x452934;
 loop { match pc {
 0x452934 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x452984; continue; }
  pc = 0x45293f; continue;
 }
 0x45293f => {
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xa8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x452951); f_0045f848(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x452973; continue; }
  pc = 0x452955; continue;
 }
 0x452955 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x45295e); f_0045f4b8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x452973); f_0045f530(cpu);
  pc = 0x452973; continue;
 }
 0x452973 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x45297a); f_0044a120(cpu);
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x452984 => {
  { let v = 0x5eu32; cpu.push(v); }
  { let v = 0x47d0c0u32; cpu.push(v); }
  cpu.push(0x452990); f_00442884(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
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
pub fn f_004529a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4529a0); }
 let mut pc: u32 = 0x4529a0;
 loop { match pc {
 0x4529a0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4529b6; continue; }
  pc = 0x4529a7; continue;
 }
 0x4529a7 => {
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4529b6 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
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
pub fn f_004529c4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4529c4); }
 let mut pc: u32 = 0x4529c4;
 loop { match pc {
 0x4529c4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x4529d2); f_00449e20(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4529f2; continue; }
  pc = 0x4529d6; continue;
 }
 0x4529d6 => {
  { cpu.sub32(cpu.r32(0x7cu32.wrapping_add(cpu.ebx)), 0xffffffffu32); }
  if cpu.zf { pc = 0x4529fd; continue; }
  pc = 0x4529dc; continue;
 }
 0x4529dc => {
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  cpu.push(0x4529e7); f_0042c84c(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  cpu.push(0x4529f2); f_0044a0a4(cpu);
  pc = 0x4529f2; continue;
 }
 0x4529f2 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4529fd => {
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  cpu.push(0x452a05); f_0042af84(cpu);
  cpu.push(0x452a0a); f_0042c84c(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  cpu.push(0x452a15); f_0044a0a4(cpu);
  cpu.poll(); pc = 0x4529f2; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00452a18(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x452a18); }
 let mut pc: u32 = 0x452a18;
 loop { match pc {
 0x452a18 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x452a3f; continue; }
  pc = 0x452a1f; continue;
 }
 0x452a1f => {
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x452a36; continue; }
  pc = 0x452a29; continue;
 }
 0x452a29 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xa8u32.wrapping_add(cpu.eax), v); }
  cpu.push(0x452a36); f_004529c4(cpu);
  pc = 0x452a36; continue;
 }
 0x452a36 => {
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x452a3f => {
  { let v = 0x9du32; cpu.push(v); }
  { let v = 0x47d0c0u32; cpu.push(v); }
  cpu.push(0x452a4e); f_00442884(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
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
pub fn f_00452a5c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x452a5c); }
 let mut pc: u32 = 0x452a5c;
 loop { match pc {
 0x452a5c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  if cpu.zf { pc = 0x452b3e; continue; }
  pc = 0x452a75; continue;
 }
 0x452a75 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x452a7c); f_00449e20(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x452a91; continue; }
  pc = 0x452a80; continue;
 }
 0x452a80 => {
  cpu.push(0x452a85); f_0045c584(cpu);
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x452a8f); f_0045c598(cpu);
  cpu.poll(); pc = 0x452a75; continue;
 }
 0x452a91 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x452a9d); f_0044a150(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x452aac); f_0045a39c(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if cpu.zf { pc = 0x452b17; continue; }
  pc = 0x452ab7; continue;
 }
 0x452ab7 => {
  { let v: u32 = cpu.esi; cpu.w32(0x7cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x452ac1); f_0042c584(cpu);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x452adb; continue; }
  pc = 0x452ac6; continue;
 }
 0x452ac6 => {
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x88u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8cu32.wrapping_add(cpu.ebx), v); }
  pc = 0x452b0b; continue;
 }
 0x452adb => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x452ae7); f_0042a92c(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = 0x50u32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  cpu.push(0x452af5); f_0045a678(cpu);
  { let v: u32 = cpu.esi; cpu.w32(0x88u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x90u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0x1u32; cpu.w32(0x8cu32.wrapping_add(cpu.ebx), v); }
  pc = 0x452b0b; continue;
 }
 0x452b0b => {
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
 0x452b17 => {
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x9cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x88u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8cu32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x452b3c); f_0044a1d0(cpu);
  cpu.poll(); pc = 0x452b0b; continue;
 }
 0x452b3e => {
  { let v = 0xb2u32; cpu.push(v); }
  { let v = 0x47d0c0u32; cpu.push(v); }
  cpu.push(0x452b4d); f_00442884(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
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
pub fn f_00452b5c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x452b5c); }
 let mut pc: u32 = 0x452b5c;
 loop { match pc {
 0x452b5c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x452bbf; continue; }
  pc = 0x452b70; continue;
 }
 0x452b70 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x452b77); f_00449e20(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x452ba0; continue; }
  pc = 0x452b7b; continue;
 }
 0x452b7b => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x452b88); f_00449cdc(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x452b95); f_0045a2b0(cpu);
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x452ba0 => {
  { let v = 0xe8u32; cpu.push(v); }
  { let v = 0x47d0c0u32; cpu.push(v); }
  cpu.push(0x452baf); f_00442884(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x452bbf => {
  { let v = 0xe7u32; cpu.push(v); }
  { let v = 0x47d0c0u32; cpu.push(v); }
  cpu.push(0x452bce); f_00442884(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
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
pub fn f_00452be0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x452be0); }
 let mut pc: u32 = 0x452be0;
 loop { match pc {
 0x452be0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0x70u32.wrapping_add(cpu.eax)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x452bef; continue; }
  pc = 0x452be9; continue;
 }
 0x452be9 => {
  { cpu.sub32(cpu.r32(0x74u32.wrapping_add(cpu.eax)), 0xffffffffu32); }
  if cpu.zf { pc = 0x452bfd; continue; }
  pc = 0x452bef; continue;
 }
 0x452bef => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x452bfd => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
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
pub fn f_00452c08(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x452c08); }
 let mut pc: u32 = 0x452c08;
 loop { match pc {
 0x452c08 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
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
pub fn f_00452c1c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x452c1c); }
 let mut pc: u32 = 0x452c1c;
 loop { match pc {
 0x452c1c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xacu32.wrapping_add(cpu.edx), v); }
  cpu.push(0x452c33); f_00452838(cpu);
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
pub fn f_00452c3c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x452c3c); }
 let mut pc: u32 = 0x452c3c;
 loop { match pc {
 0x452c3c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.sub32(cpu.eax, 0x0u32); }
  if (cpu.sf != cpu.of) { pc = 0x452c49; continue; }
  pc = 0x452c44; continue;
 }
 0x452c44 => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.sf != cpu.of) { pc = 0x452c64; continue; }
  pc = 0x452c49; continue;
 }
 0x452c49 => {
  { let v = 0x151u32; cpu.push(v); }
  { let v = 0x47d0c0u32; cpu.push(v); }
  cpu.push(0x452c58); f_00442884(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x452c64 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 3u32); cpu.ecx = v; }
  { let v: u32 = 0x5c2700u32.wrapping_add(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xb4u32.wrapping_add(cpu.ecx), v); }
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
pub fn f_00452c88(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x452c88); }
 let mut pc: u32 = 0x452c88;
 loop { match pc {
 0x452c88 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.sub32(cpu.eax, 0x0u32); }
  if (cpu.sf != cpu.of) { pc = 0x452c95; continue; }
  pc = 0x452c90; continue;
 }
 0x452c90 => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.sf != cpu.of) { pc = 0x452cb2; continue; }
  pc = 0x452c95; continue;
 }
 0x452c95 => {
  { let v = 0x158u32; cpu.push(v); }
  { let v = 0x47d0c0u32; cpu.push(v); }
  cpu.push(0x452ca4); f_00442884(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x452cb2 => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 3u32); cpu.edx = v; }
  { let v: u32 = 0x5c2700u32.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xb4u32.wrapping_add(cpu.edx)); cpu.eax = v; }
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
pub fn f_00452d2c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x452d2c); }
 let mut pc: u32 = 0x452d2c;
 loop { match pc {
 0x452d2c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x452d38); f_00453dac(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x452d5c; continue; }
  pc = 0x452d3c; continue;
 }
 0x452d3c => {
  { let v = 0x181u32; cpu.push(v); }
  { let v = 0x47d0c0u32; cpu.push(v); }
  cpu.push(0x452d4b); f_00442884(cpu);
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x452d5c => {
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.eax)); cpu.eax = v; }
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
pub fn f_00452d70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x452d70); }
 let mut pc: u32 = 0x452d70;
 loop { match pc {
 0x452d70 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  cpu.push(0x452d8f); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x452e71; continue; }
  pc = 0x452d98; continue;
 }
 0x452d98 => {
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x452da8); f_0044cc10(cpu);
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.edi); cpu.ebx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x1b0u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x452e03; continue; }
  pc = 0x452dbc; continue;
 }
 0x452dbc => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x452dca); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x452dfe; continue; }
  pc = 0x452dcf; continue;
 }
 0x452dcf => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  cpu.push(0x452ddd); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x452df2; continue; }
  pc = 0x452de2; continue;
 }
 0x452de2 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x1b0u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x452dbc; continue; }
  pc = 0x452df0; continue;
 }
 0x452df0 => {
  pc = 0x452e03; continue;
 }
 0x452df2 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x452e03; continue;
 }
 0x452dfe => {
  { let v: u32 = 0x1b0u32; cpu.ebx = v; }
  pc = 0x452e03; continue;
 }
 0x452e03 => {
  { cpu.sub32(cpu.ebx, 0x1b0u32); }
  if !cpu.zf { pc = 0x452e5e; continue; }
  pc = 0x452e0f; continue;
 }
 0x452e0f => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.edi); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x452e5e; continue; }
  pc = 0x452e1d; continue;
 }
 0x452e1d => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x452e2b); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x452e59; continue; }
  pc = 0x452e30; continue;
 }
 0x452e30 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  cpu.push(0x452e3e); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x452e4d; continue; }
  pc = 0x452e43; continue;
 }
 0x452e43 => {
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.sf == cpu.of) { cpu.poll(); pc = 0x452e1d; continue; }
  pc = 0x452e4b; continue;
 }
 0x452e4b => {
  pc = 0x452e5e; continue;
 }
 0x452e4d => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x452e5e; continue;
 }
 0x452e59 => {
  { let v: u32 = 0xffffffffu32; cpu.ebx = v; }
  pc = 0x452e5e; continue;
 }
 0x452e5e => {
  { cpu.sub32(cpu.ebx, 0x0u32); }
  if (cpu.sf == cpu.of) { pc = 0x452e7b; continue; }
  pc = 0x452e63; continue;
 }
 0x452e63 => {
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
 0x452e71 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x452e7b; continue;
 }
 0x452e7b => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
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
pub fn f_00452e8c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x452e8c); }
 let mut pc: u32 = 0x452e8c;
 loop { match pc {
 0x452e8c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  cpu.push(0x452eb1); f_0044cc10(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x452ec8); f_0042c584(cpu);
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x4u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x453058; continue; }
  pc = 0x452ed4; continue;
 }
 0x452ed4 => {
  { let v: u32 = cpu.r32(0x47d0dcu32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  cpu.poll(); pc = cpu.eax; continue;
 }
 0x453058 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0xffffffffu32); }
  if cpu.zf { pc = 0x453065; continue; }
  pc = 0x45305d; continue;
 }
 0x45305d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x453073; continue; }
  pc = 0x453065; continue;
 }
 0x453065 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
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
 0x453073 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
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
pub fn f_00452edd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x452edd); }
 let mut pc: u32 = 0x452edd;
 loop { match pc {
 0x452edd => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  cpu.push(0x452eea); f_0042c1a0(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  cpu.push(0x452efb); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x453058; continue; }
  pc = 0x452f04; continue;
 }
 0x452f04 => {
  { let v = 0x7fu32; cpu.push(v); }
  { let v = 0x47d108u32; cpu.push(v); }
  cpu.push(0x452f10); f_00442884(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x453058; continue;
 }
 0x453058 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0xffffffffu32); }
  if cpu.zf { pc = 0x453065; continue; }
  pc = 0x45305d; continue;
 }
 0x45305d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x453073; continue; }
  pc = 0x453065; continue;
 }
 0x453065 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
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
 0x453073 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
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
pub fn f_00452f18(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x452f18); }
 let mut pc: u32 = 0x452f18;
 loop { match pc {
 0x452f18 => {
  cpu.push(0x452f1d); f_0044da5c(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x453058; continue; }
  pc = 0x452f2c; continue;
 }
 0x452f2c => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x452f2f; continue;
 }
 0x452f2f => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x452f3d); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x452f55; continue; }
  pc = 0x452f42; continue;
 }
 0x452f42 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  cpu.push(0x452f50); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x452f62; continue; }
  pc = 0x452f55; continue;
 }
 0x452f55 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x452f2f; continue; }
  pc = 0x452f5a; continue;
 }
 0x452f5a => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x453058; continue;
 }
 0x452f62 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x453058; continue;
 }
 0x453058 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0xffffffffu32); }
  if cpu.zf { pc = 0x453065; continue; }
  pc = 0x45305d; continue;
 }
 0x45305d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x453073; continue; }
  pc = 0x453065; continue;
 }
 0x453065 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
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
 0x453073 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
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
pub fn f_00452f71(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x452f71); }
 let mut pc: u32 = 0x452f71;
 loop { match pc {
 0x452f71 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  if (cpu.sf != cpu.of) { pc = 0x453058; continue; }
  pc = 0x452f7b; continue;
 }
 0x452f7b => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x452f89); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x452fa1; continue; }
  pc = 0x452f8e; continue;
 }
 0x452f8e => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  cpu.push(0x452f9c); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x452fa9; continue; }
  pc = 0x452fa1; continue;
 }
 0x452fa1 => {
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  if (cpu.sf == cpu.of) { cpu.poll(); pc = 0x452f7b; continue; }
  pc = 0x452fa4; continue;
 }
 0x452fa4 => {
  pc = 0x453058; continue;
 }
 0x452fa9 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x453058; continue;
 }
 0x453058 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0xffffffffu32); }
  if cpu.zf { pc = 0x453065; continue; }
  pc = 0x45305d; continue;
 }
 0x45305d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x453073; continue; }
  pc = 0x453065; continue;
 }
 0x453065 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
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
 0x453073 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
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
pub fn f_00452fb5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x452fb5); }
 let mut pc: u32 = 0x452fb5;
 loop { match pc {
 0x452fb5 => {
  cpu.push(0x452fba); f_0044da90(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x453058; continue; }
  pc = 0x452fc6; continue;
 }
 0x452fc6 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  pc = 0x452fce; continue;
 }
 0x452fce => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x452fdc); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x452ff4; continue; }
  pc = 0x452fe1; continue;
 }
 0x452fe1 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  cpu.push(0x452fef); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x453001; continue; }
  pc = 0x452ff4; continue;
 }
 0x452ff4 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x452fce; continue; }
  pc = 0x452ff9; continue;
 }
 0x452ff9 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x453058; continue;
 }
 0x453001 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x453058; continue;
 }
 0x453058 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0xffffffffu32); }
  if cpu.zf { pc = 0x453065; continue; }
  pc = 0x45305d; continue;
 }
 0x45305d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x453073; continue; }
  pc = 0x453065; continue;
 }
 0x453065 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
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
 0x453073 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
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
pub fn f_00453015(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x453015); }
 let mut pc: u32 = 0x453015;
 loop { match pc {
 0x453015 => {
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  if (cpu.sf != cpu.of) { pc = 0x453058; continue; }
  pc = 0x45301c; continue;
 }
 0x45301c => {
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  pc = 0x453021; continue;
 }
 0x453021 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x45302f); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x453047; continue; }
  pc = 0x453034; continue;
 }
 0x453034 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  cpu.push(0x453042); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x45304c; continue; }
  pc = 0x453047; continue;
 }
 0x453047 => {
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  if (cpu.sf == cpu.of) { cpu.poll(); pc = 0x453021; continue; }
  pc = 0x45304a; continue;
 }
 0x45304a => {
  pc = 0x453058; continue;
 }
 0x45304c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x453058; continue;
 }
 0x453058 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0xffffffffu32); }
  if cpu.zf { pc = 0x453065; continue; }
  pc = 0x45305d; continue;
 }
 0x45305d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x453073; continue; }
  pc = 0x453065; continue;
 }
 0x453065 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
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
 0x453073 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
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
pub fn f_00453084(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x453084); }
 let mut pc: u32 = 0x453084;
 loop { match pc {
 0x453084 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  cpu.push(0x4530a9); f_0044cc10(cpu);
  { let v: u32 = cpu.r32(0x5c26f8u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x4u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4533e7; continue; }
  pc = 0x4530b7; continue;
 }
 0x4530b7 => {
  { let v: u32 = cpu.r32(0x47d0f4u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  cpu.poll(); pc = cpu.eax; continue;
 }
 0x4533e7 => {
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
pub fn f_004530c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4530c0); }
 let mut pc: u32 = 0x4530c0;
 loop { match pc {
 0x4530c0 => {
  cpu.push(0x4530c5); f_0044da5c(cpu);
  { let v: u32 = 0x1u32.wrapping_add(cpu.esi); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if (cpu.sf == cpu.of) { pc = 0x4533e7; continue; }
  pc = 0x4530d2; continue;
 }
 0x4530d2 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  pc = 0x4530d5; continue;
 }
 0x4530d5 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x4530e3); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x4530f2; continue; }
  pc = 0x4530e8; continue;
 }
 0x4530e8 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x4530d5; continue; }
  pc = 0x4530ed; continue;
 }
 0x4530ed => {
  pc = 0x4533e7; continue;
 }
 0x4530f2 => {
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = 0x3u32.wrapping_add(cpu.ebx); cpu.esi = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x453106); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x4535f5; continue; }
  pc = 0x45310f; continue;
 }
 0x45310f => {
  { let v: u32 = 0x2u32.wrapping_add(cpu.ebx); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x453121); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x4535d3; continue; }
  pc = 0x45312a; continue;
 }
 0x45312a => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x45313c); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x4535b1; continue; }
  pc = 0x453145; continue;
 }
 0x453145 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x45315b); f_00452d70(cpu);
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
 0x4533e7 => {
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
 0x4535b1 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x4535c7); f_00452d70(cpu);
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
 0x4535d3 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x4535e9); f_00452d70(cpu);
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
 0x4535f5 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x45360b); f_00452d70(cpu);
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
pub fn f_00453167(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x453167); }
 let mut pc: u32 = 0x453167;
 loop { match pc {
 0x453167 => {
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  if (cpu.sf != cpu.of) { pc = 0x4533e7; continue; }
  pc = 0x453170; continue;
 }
 0x453170 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  pc = 0x453173; continue;
 }
 0x453173 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x453181); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x45318e; continue; }
  pc = 0x453186; continue;
 }
 0x453186 => {
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  if (cpu.sf == cpu.of) { cpu.poll(); pc = 0x453173; continue; }
  pc = 0x453189; continue;
 }
 0x453189 => {
  pc = 0x4533e7; continue;
 }
 0x45318e => {
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = 0xfffffffdu32.wrapping_add(cpu.ebx); cpu.esi = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x4531a2); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x45365b; continue; }
  pc = 0x4531ab; continue;
 }
 0x4531ab => {
  { let v: u32 = 0xfffffffeu32.wrapping_add(cpu.ebx); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x4531bd); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x453639; continue; }
  pc = 0x4531c6; continue;
 }
 0x4531c6 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ebx); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x4531d8); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x453617; continue; }
  pc = 0x4531e1; continue;
 }
 0x4531e1 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x4531f7); f_00452d70(cpu);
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
 0x4533e7 => {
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
 0x453617 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x45362d); f_00452d70(cpu);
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
 0x453639 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x45364f); f_00452d70(cpu);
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
 0x45365b => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x453671); f_00452d70(cpu);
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
pub fn f_00453203(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x453203); }
 let mut pc: u32 = 0x453203;
 loop { match pc {
 0x453203 => {
  cpu.push(0x453208); f_0044da90(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if (cpu.sf == cpu.of) { pc = 0x4533e7; continue; }
  pc = 0x453216; continue;
 }
 0x453216 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x453224); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x453233; continue; }
  pc = 0x453229; continue;
 }
 0x453229 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x453216; continue; }
  pc = 0x45322e; continue;
 }
 0x45322e => {
  pc = 0x4533e7; continue;
 }
 0x453233 => {
  { let v: u32 = 0x3u32.wrapping_add(cpu.ebx); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x453244); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x4536bf; continue; }
  pc = 0x45324d; continue;
 }
 0x45324d => {
  { let v: u32 = 0x2u32.wrapping_add(cpu.ebx); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x45325e); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x45369e; continue; }
  pc = 0x453267; continue;
 }
 0x453267 => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x453278); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x45367d; continue; }
  pc = 0x453281; continue;
 }
 0x453281 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  cpu.push(0x453296); f_00452d70(cpu);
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
 0x4533e7 => {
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
 0x45367d => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  cpu.push(0x453692); f_00452d70(cpu);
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
 0x45369e => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  cpu.push(0x4536b3); f_00452d70(cpu);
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
 0x4536bf => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  cpu.push(0x4536d4); f_00452d70(cpu);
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
pub fn f_004532a2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4532a2); }
 let mut pc: u32 = 0x4532a2;
 loop { match pc {
 0x4532a2 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  if (cpu.sf != cpu.of) { pc = 0x4533e7; continue; }
  pc = 0x4532ac; continue;
 }
 0x4532ac => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x4532ba); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x4532c7; continue; }
  pc = 0x4532bf; continue;
 }
 0x4532bf => {
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  if (cpu.sf == cpu.of) { cpu.poll(); pc = 0x4532ac; continue; }
  pc = 0x4532c2; continue;
 }
 0x4532c2 => {
  pc = 0x4533e7; continue;
 }
 0x4532c7 => {
  { let v: u32 = 0xfffffffdu32.wrapping_add(cpu.ebx); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x4532d8); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x453722; continue; }
  pc = 0x4532e1; continue;
 }
 0x4532e1 => {
  { let v: u32 = 0xfffffffeu32.wrapping_add(cpu.ebx); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x4532f2); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x453701; continue; }
  pc = 0x4532fb; continue;
 }
 0x4532fb => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ebx); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x45330c); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x4536e0; continue; }
  pc = 0x453315; continue;
 }
 0x453315 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  cpu.push(0x45332a); f_00452d70(cpu);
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
 0x4533e7 => {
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
 0x4536e0 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  cpu.push(0x4536f5); f_00452d70(cpu);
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
 0x453701 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  cpu.push(0x453716); f_00452d70(cpu);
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
 0x453722 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  cpu.push(0x453737); f_00452d70(cpu);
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
pub fn f_00453336(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x453336); }
 let mut pc: u32 = 0x453336;
 loop { match pc {
 0x453336 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = 0x1b0u32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, cpu.edx); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf == cpu.of) { pc = 0x453373; continue; }
  pc = 0x45334d; continue;
 }
 0x45334d => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x45335b); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x453542; continue; }
  pc = 0x453364; continue;
 }
 0x453364 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = 0x1b0u32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.ebx, cpu.edx); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x45334d; continue; }
  pc = 0x453373; continue;
 }
 0x453373 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf != cpu.of) { pc = 0x45339f; continue; }
  pc = 0x453380; continue;
 }
 0x453380 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x45338e); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x4534d3; continue; }
  pc = 0x453397; continue;
 }
 0x453397 => {
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.sf == cpu.of) { cpu.poll(); pc = 0x453380; continue; }
  pc = 0x45339f; continue;
 }
 0x45339f => {
  cpu.push(0x4533a4); f_0044da90(cpu);
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if (cpu.sf == cpu.of) { pc = 0x4533c9; continue; }
  pc = 0x4533ad; continue;
 }
 0x4533ad => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x4533bb); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x453464; continue; }
  pc = 0x4533c4; continue;
 }
 0x4533c4 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x4533ad; continue; }
  pc = 0x4533c9; continue;
 }
 0x4533c9 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x0u32); }
  if (cpu.sf != cpu.of) { pc = 0x4533e7; continue; }
  pc = 0x4533d1; continue;
 }
 0x4533d1 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x4533df); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x4533f5; continue; }
  pc = 0x4533e4; continue;
 }
 0x4533e4 => {
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  if (cpu.sf == cpu.of) { cpu.poll(); pc = 0x4533d1; continue; }
  pc = 0x4533e7; continue;
 }
 0x4533e7 => {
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
 0x4533f5 => {
  { let v: u32 = 0xfffffffdu32.wrapping_add(cpu.ebx); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x453406); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x453785; continue; }
  pc = 0x45340f; continue;
 }
 0x45340f => {
  { let v: u32 = 0xfffffffeu32.wrapping_add(cpu.ebx); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x453420); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x453764; continue; }
  pc = 0x453429; continue;
 }
 0x453429 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ebx); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x45343a); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x453743; continue; }
  pc = 0x453443; continue;
 }
 0x453443 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  cpu.push(0x453458); f_00452d70(cpu);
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
 0x453464 => {
  { let v: u32 = 0x3u32.wrapping_add(cpu.ebx); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x453475); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x4537e8; continue; }
  pc = 0x45347e; continue;
 }
 0x45347e => {
  { let v: u32 = 0x2u32.wrapping_add(cpu.ebx); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x45348f); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x4537c7; continue; }
  pc = 0x453498; continue;
 }
 0x453498 => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x4534a9); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x4537a6; continue; }
  pc = 0x4534b2; continue;
 }
 0x4534b2 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  cpu.push(0x4534c7); f_00452d70(cpu);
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
 0x4534d3 => {
  { let v: u32 = 0xfffffffdu32.wrapping_add(cpu.ebx); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x4534e4); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x45384b; continue; }
  pc = 0x4534ed; continue;
 }
 0x4534ed => {
  { let v: u32 = 0xfffffffeu32.wrapping_add(cpu.ebx); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x4534fe); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x45382a; continue; }
  pc = 0x453507; continue;
 }
 0x453507 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ebx); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x453518); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x453809; continue; }
  pc = 0x453521; continue;
 }
 0x453521 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  cpu.push(0x453536); f_00452d70(cpu);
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
 0x453542 => {
  { let v: u32 = 0x3u32.wrapping_add(cpu.ebx); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x453553); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x4538ae; continue; }
  pc = 0x45355c; continue;
 }
 0x45355c => {
  { let v: u32 = 0x2u32.wrapping_add(cpu.ebx); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x45356d); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x45388d; continue; }
  pc = 0x453576; continue;
 }
 0x453576 => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x453587); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x45386c; continue; }
  pc = 0x453590; continue;
 }
 0x453590 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  cpu.push(0x4535a5); f_00452d70(cpu);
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
 0x453743 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  cpu.push(0x453758); f_00452d70(cpu);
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
 0x453764 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  cpu.push(0x453779); f_00452d70(cpu);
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
 0x453785 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  cpu.push(0x45379a); f_00452d70(cpu);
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
 0x4537a6 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  cpu.push(0x4537bb); f_00452d70(cpu);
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
 0x4537c7 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  cpu.push(0x4537dc); f_00452d70(cpu);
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
 0x4537e8 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  cpu.push(0x4537fd); f_00452d70(cpu);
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
 0x453809 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  cpu.push(0x45381e); f_00452d70(cpu);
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
 0x45382a => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  cpu.push(0x45383f); f_00452d70(cpu);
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
 0x45384b => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  cpu.push(0x453860); f_00452d70(cpu);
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
 0x45386c => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  cpu.push(0x453881); f_00452d70(cpu);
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
 0x45388d => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  cpu.push(0x4538a2); f_00452d70(cpu);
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
 0x4538ae => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  cpu.push(0x4538c3); f_00452d70(cpu);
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
pub fn f_004538d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4538d0); }
 let mut pc: u32 = 0x4538d0;
 loop { match pc {
 0x4538d0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x4538eb); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x453949; continue; }
  pc = 0x4538f4; continue;
 }
 0x4538f4 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = 0x4u32; cpu.ecx = v; }
  cpu.push(0x453902); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x453929; continue; }
  pc = 0x453907; continue;
 }
 0x453907 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  cpu.push(0x45391d); f_00452e8c(cpu);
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
 0x453929 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x45393d); f_00453084(cpu);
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
 0x453949 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x45395d); f_00452d70(cpu);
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
pub fn f_0045396c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45396c); }
 let mut pc: u32 = 0x45396c;
 loop { match pc {
 0x45396c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  cpu.push(0x45398b); f_00452be0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x453996; continue; }
  pc = 0x45398f; continue;
 }
 0x45398f => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x453996); f_00449570(cpu);
  pc = 0x453996; continue;
 }
 0x453996 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x45399d); f_00452c1c(cpu);
  { let v: u32 = cpu.inc32(cpu.r32(0xb0u32.wrapping_add(cpu.ebx))); cpu.w32(0xb0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xacu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x80u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xb8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xbcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xa4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x58u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xc0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xc4u32.wrapping_add(cpu.ebx), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x453a70; continue; }
  pc = 0x4539eb; continue;
 }
 0x4539eb => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x453a06); f_004538d0(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x453a13); f_0044c418(cpu);
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if !cpu.zf { pc = 0x453a2b; continue; }
  pc = 0x453a1a; continue;
 }
 0x453a1a => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c26f4u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x5c26f0u32, v); }
  pc = 0x453a2b; continue;
 }
 0x453a2b => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x453c07; continue; }
  pc = 0x453a36; continue;
 }
 0x453a36 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x453a46); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x453be7; continue; }
  pc = 0x453a4f; continue;
 }
 0x453a4f => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  cpu.push(0x453a5f); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x453bc7; continue; }
  pc = 0x453a68; continue;
 }
 0x453a68 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  pc = 0x453aa3; continue;
 }
 0x453a70 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x453a86); f_0044c418(cpu);
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if cpu.zf { pc = 0x453a92; continue; }
  pc = 0x453a8d; continue;
 }
 0x453a8d => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  pc = 0x453aa3; continue;
 }
 0x453a92 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c26f4u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x5c26f0u32, v); }
  pc = 0x453aa3; continue;
 }
 0x453aa3 => {
  { let v: u32 = cpu.r32(0x50u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x453ab1); f_004649b7(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0x6u32); }
  if (cpu.sf == cpu.of) { pc = 0x453ad6; continue; }
  pc = 0x453ab9; continue;
 }
 0x453ab9 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x453aca); f_004649b7(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (cpu.sf != cpu.of) { pc = 0x453c51; continue; }
  pc = 0x453ad6; continue;
 }
 0x453ad6 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x453b16; continue; }
  pc = 0x453ada; continue;
 }
 0x453ada => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x453aea); f_0045a39c(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x453af8); f_0042c584(cpu);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x453b16; continue; }
  pc = 0x453afd; continue;
 }
 0x453afd => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x94u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  cpu.push(0x453b16); f_0042a208(cpu);
  pc = 0x453b16; continue;
 }
 0x453b16 => {
  { cpu.sub32(cpu.r32(0xa0u32.wrapping_add(cpu.ebx)), 0x1u32); }
  if cpu.zf { pc = 0x453b38; continue; }
  pc = 0x453b1f; continue;
 }
 0x453b1f => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x453b2f); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x453c1c; continue; }
  pc = 0x453b38; continue;
 }
 0x453b38 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x453b45); f_00450414(cpu);
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x453b52); f_00450468(cpu);
  { cpu.sub32(cpu.r32(0x6cu32.wrapping_add(cpu.ebx)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x453b60; continue; }
  pc = 0x453b58; continue;
 }
 0x453b58 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x453c3c; continue; }
  pc = 0x453b60; continue;
 }
 0x453b60 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x453b74; continue; }
  pc = 0x453b67; continue;
 }
 0x453b67 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  cpu.push(0x453b72); f_0044a640(cpu);
  pc = 0x453b83; continue;
 }
 0x453b74 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x453b83); f_0044a640(cpu);
  pc = 0x453b83; continue;
 }
 0x453b83 => {
  { let v: u32 = cpu.r32(0x88u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0xffffffffu32); }
  if cpu.zf { pc = 0x453bae; continue; }
  pc = 0x453b8e; continue;
 }
 0x453b8e => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x453bae; continue; }
  pc = 0x453b92; continue;
 }
 0x453b92 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x453bac); f_00451580(cpu);
  pc = 0x453bb5; continue;
 }
 0x453bae => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x453bb5); f_004506fc(cpu);
  pc = 0x453bb5; continue;
 }
 0x453bb5 => {
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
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
 0x453bc7 => {
  { let v = 0x1c7u32; cpu.push(v); }
  { let v = 0x47d108u32; cpu.push(v); }
  cpu.push(0x453bd6); f_00442884(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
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
 0x453be7 => {
  { let v = 0x1c6u32; cpu.push(v); }
  { let v = 0x47d108u32; cpu.push(v); }
  cpu.push(0x453bf6); f_00442884(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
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
 0x453c07 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x453c0e); f_00450274(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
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
 0x453c1c => {
  { let v = 0x1e4u32; cpu.push(v); }
  { let v = 0x47d108u32; cpu.push(v); }
  cpu.push(0x453c2b); f_00442884(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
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
 0x453c3c => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x453c43); f_00450274(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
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
 0x453c51 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x453c58); f_00450274(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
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
pub fn f_00453c68(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x453c68); }
 let mut pc: u32 = 0x453c68;
 loop { match pc {
 0x453c68 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c26f8u32, v); }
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
pub fn f_00453c7c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x453c7c); }
 let mut pc: u32 = 0x453c7c;
 loop { match pc {
 0x453c7c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x5c26f4u32); cpu.eax = v; }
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
pub fn f_00453c90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x453c90); }
 let mut pc: u32 = 0x453c90;
 loop { match pc {
 0x453c90 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x5c26f0u32); cpu.eax = v; }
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
pub fn f_00453cb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x453cb0); }
 let mut pc: u32 = 0x453cb0;
 loop { match pc {
 0x453cb0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x453d0a; continue; }
  pc = 0x453cc3; continue;
 }
 0x453cc3 => {
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x453d0a; continue; }
  pc = 0x453ccd; continue;
 }
 0x453ccd => {
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  cpu.push(0x453cd5); f_0045a560(cpu);
  { let v: u32 = cpu.r32(0x98u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if cpu.zf { pc = 0x453d00; continue; }
  pc = 0x453cdf; continue;
 }
 0x453cdf => {
  { cpu.sub32(cpu.edx, 0xffffffffu32); }
  if cpu.zf { pc = 0x453cfa; continue; }
  pc = 0x453ce4; continue;
 }
 0x453ce4 => {
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x453cf1; continue; }
  pc = 0x453ce8; continue;
 }
 0x453ce8 => {
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x98u32.wrapping_add(cpu.ebx), v); }
  pc = 0x453d00; continue;
 }
 0x453cf1 => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x98u32.wrapping_add(cpu.ebx), v); }
  pc = 0x453d00; continue;
 }
 0x453cfa => {
  { let v: u32 = cpu.eax; cpu.w32(0x98u32.wrapping_add(cpu.ebx), v); }
  pc = 0x453d00; continue;
 }
 0x453d00 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x453d0a => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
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
pub fn f_00453d14(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x453d14); }
 let mut pc: u32 = 0x453d14;
 loop { match pc {
 0x453d14 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x98u32.wrapping_add(cpu.eax), v); }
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
pub fn f_00453d28(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x453d28); }
 let mut pc: u32 = 0x453d28;
 loop { match pc {
 0x453d28 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  cpu.push(0x453d34); f_0044c418(cpu);
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if cpu.zf { pc = 0x453d6d; continue; }
  pc = 0x453d38; continue;
 }
 0x453d38 => {
  { cpu.sub32(cpu.ebx, 0xfffffffeu32); }
  if cpu.zf { pc = 0x453d6d; continue; }
  pc = 0x453d3d; continue;
 }
 0x453d3d => {
  { cpu.sub32(cpu.ebx, cpu.r32(0x5c27c8u32)); }
  if cpu.zf { pc = 0x453d9b; continue; }
  pc = 0x453d49; continue;
 }
 0x453d49 => {
  { let v: u32 = cpu.r32(0x5c27c8u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x453d86; continue; }
  pc = 0x453d52; continue;
 }
 0x453d52 => {
  { let v: u32 = 0x47d130u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x453d61); f_0043e9ec(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x453d6d => {
  cpu.push(0x453d72); f_0044c418(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x5c2700u32, v); }
  { let v: u32 = 0x5c2700u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x453d86 => {
  { let v: u32 = 0x5c27c8u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x5c27c8u32, v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x453d9b => {
  { let v: u32 = 0x5c27c8u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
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
pub fn f_00453dac(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x453dac); }
 let mut pc: u32 = 0x453dac;
 loop { match pc {
 0x453dac => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  cpu.push(0x453db8); f_0044c418(cpu);
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if cpu.zf { pc = 0x453dd8; continue; }
  pc = 0x453dbc; continue;
 }
 0x453dbc => {
  { cpu.sub32(cpu.ebx, 0xfffffffeu32); }
  if cpu.zf { pc = 0x453dd8; continue; }
  pc = 0x453dc1; continue;
 }
 0x453dc1 => {
  { cpu.sub32(cpu.ebx, cpu.r32(0x5c27c8u32)); }
  if !cpu.zf { pc = 0x453de7; continue; }
  pc = 0x453dc9; continue;
 }
 0x453dc9 => {
  { let v: u32 = 0x5c27c8u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x453dd8 => {
  { let v: u32 = 0x5c2700u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x453de7 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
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
pub fn f_00453df4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x453df4); }
 let mut pc: u32 = 0x453df4;
 loop { match pc {
 0x453df4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x5c2700u32; cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x190u32; cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.stos(4, true); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x453e16; continue; }
  pc = 0x453e14; continue;
 }
 0x453e14 => {
  { cpu.stos(1, true); }
  pc = 0x453e16; continue;
 }
 0x453e16 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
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
pub fn f_00453e24(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x453e24); }
 let mut pc: u32 = 0x453e24;
 loop { match pc {
 0x453e24 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x453e32); f_0044a75c(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x54u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x50u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x58u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x60u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x5cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x68u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x64u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x6cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x74u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x70u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x78u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x7cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x80u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x84u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x88u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x90u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x94u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x98u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x9cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xa8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xacu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xb0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xb4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xbcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xb8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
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
pub fn f_00453ec4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x453ec4); }
 let mut pc: u32 = 0x453ec4;
 loop { match pc {
 0x453ec4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x453ecb; continue;
 }
 0x453ecb => {
  { let v: u32 = 0x5c2700u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  cpu.push(0x453ed6); f_00453e24(cpu);
  { let v: u32 = cpu.ebx.wrapping_add(0xc8u32); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x190u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x453ecb; continue; }
  pc = 0x453ee4; continue;
 }
 0x453ee4 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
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
pub fn f_00453ef0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x453ef0); }
 let mut pc: u32 = 0x453ef0;
 loop { match pc {
 0x453ef0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x453f0a); f_0044a150(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  cpu.push(0x453f19); f_0045a39c(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if !cpu.zf { pc = 0x453f2c; continue; }
  pc = 0x453f20; continue;
 }
 0x453f20 => {
  { let v: u32 = 0x1u32; cpu.w32(0x9cu32.wrapping_add(cpu.ebx), v); }
  pc = 0x453f6b; continue;
 }
 0x453f2c => {
  { let v: u32 = cpu.esi; cpu.w32(0x7cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x453f36); f_0042c584(cpu);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x453f6b; continue; }
  pc = 0x453f3b; continue;
 }
 0x453f3b => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x453f47); f_0042a92c(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = 0x50u32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  cpu.push(0x453f55); f_0045a678(cpu);
  { let v: u32 = cpu.esi; cpu.w32(0x88u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x90u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0x1u32; cpu.w32(0x8cu32.wrapping_add(cpu.ebx), v); }
  pc = 0x453f6b; continue;
 }
 0x453f6b => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x453f72); f_0044a5f0(cpu);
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
pub fn f_00453f80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x453f80); }
 let mut pc: u32 = 0x453f80;
 loop { match pc {
 0x453f80 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x453f8a); f_0045c584(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x453f96); f_00453e24(cpu);
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x453fa3); f_00453ef0(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x453faa); f_0044a798(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x453fb6); f_0044a4c0(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x453fbd); f_00452934(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0xa8u32.wrapping_add(cpu.ebx), v); }
  pc = 0x453fc7; continue;
 }
 0x453fc7 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x453fce); f_0044a908(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x453fd5); f_00453cb0(cpu);
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x453fe1); f_0045c598(cpu);
  cpu.poll(); pc = 0x453fc7; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00453ff0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x453ff0); }
 let mut pc: u32 = 0x453ff0;
 loop { match pc {
 0x453ff0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x20u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45400b; continue; }
  pc = 0x454002; continue;
 }
 0x454002 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x454017; continue;
 }
 0x45400b => {
  cpu.push(0x454010); f_00440f70(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x454017; continue;
 }
 0x454017 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x45403d); f_00454eec(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x45406c; continue; }
  pc = 0x454046; continue;
 }
 0x454046 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.edi); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x45406c; continue; }
  pc = 0x454050; continue;
 }
 0x454050 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x45405d); f_00454eec(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x4u32); cpu.ebx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  if !cpu.zf { cpu.poll(); pc = 0x454050; continue; }
  pc = 0x45406c; continue;
 }
 0x45406c => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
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
pub fn f_00454080(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x454080); }
 let mut pc: u32 = 0x454080;
 loop { match pc {
 0x454080 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x5c2894u32); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if cpu.cf { pc = 0x45409c; continue; }
  pc = 0x454092; continue;
 }
 0x454092 => {
  { let v: u32 = cpu.eax.wrapping_add(0x71b4u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.cf || cpu.zf) { pc = 0x4540de; continue; }
  pc = 0x45409c; continue;
 }
 0x45409c => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47d16bu32; cpu.edx = v; }
  { let v = 0x5cu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47d150u32; cpu.push(v); }
  cpu.push(0x4540b1); f_00442884(cpu);
  { let v: u32 = 0x47d16bu32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x5cu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47d180u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x4540cc); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x4540de); f_0043e9ec(cpu);
  pc = 0x4540de; continue;
 }
 0x4540de => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  cpu.push(0x4540e7); f_00454bcc(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { cpu.poll(); pc = 0x4540de; continue; }
  pc = 0x4540ee; continue;
 }
 0x4540ee => {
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
pub fn f_004540fc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4540fc); }
 let mut pc: u32 = 0x4540fc;
 loop { match pc {
 0x4540fc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x5c2894u32); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if cpu.cf { pc = 0x454118; continue; }
  pc = 0x45410e; continue;
 }
 0x45410e => {
  { let v: u32 = cpu.eax.wrapping_add(0x71b4u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.cf || cpu.zf) { pc = 0x45415a; continue; }
  pc = 0x454118; continue;
 }
 0x454118 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47d16bu32; cpu.edx = v; }
  { let v = 0x78u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47d150u32; cpu.push(v); }
  cpu.push(0x45412d); f_00442884(cpu);
  { let v: u32 = 0x47d16bu32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x78u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47d180u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x454148); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45415a); f_0043e9ec(cpu);
  pc = 0x45415a; continue;
 }
 0x45415a => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  cpu.push(0x454163); f_00454c64(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { cpu.poll(); pc = 0x45415a; continue; }
  pc = 0x45416a; continue;
 }
 0x45416a => {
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
pub fn f_00454178(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x454178); }
 let mut pc: u32 = 0x454178;
 loop { match pc {
 0x454178 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x5c2894u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if cpu.cf { pc = 0x454192; continue; }
  pc = 0x454188; continue;
 }
 0x454188 => {
  { let v: u32 = cpu.eax.wrapping_add(0x71b4u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.cf || cpu.zf) { pc = 0x4541da; continue; }
  pc = 0x454192; continue;
 }
 0x454192 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47d16bu32; cpu.edx = v; }
  { let v = 0x93u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47d150u32; cpu.push(v); }
  cpu.push(0x4541aa); f_00442884(cpu);
  { let v: u32 = 0x47d16bu32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x93u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47d180u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x4541c8); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x4541da); f_0043e9ec(cpu);
  pc = 0x4541da; continue;
 }
 0x4541da => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x40u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x4541e6); f_00454638(cpu);
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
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
pub fn f_004541f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4541f0); }
 let mut pc: u32 = 0x4541f0;
 loop { match pc {
 0x4541f0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x5c2894u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if cpu.cf { pc = 0x45420a; continue; }
  pc = 0x454200; continue;
 }
 0x454200 => {
  { let v: u32 = cpu.eax.wrapping_add(0x71b4u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.cf || cpu.zf) { pc = 0x454252; continue; }
  pc = 0x45420a; continue;
 }
 0x45420a => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47d16bu32; cpu.edx = v; }
  { let v = 0xa8u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47d150u32; cpu.push(v); }
  cpu.push(0x454222); f_00442884(cpu);
  { let v: u32 = 0x47d16bu32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0xa8u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47d180u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x454240); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x454252); f_0043e9ec(cpu);
  pc = 0x454252; continue;
 }
 0x454252 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.edx ^ 0x10u32; cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x454262); f_004550d8(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { cpu.poll(); pc = 0x454252; continue; }
  pc = 0x454269; continue;
 }
 0x454269 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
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
pub fn f_00454274(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x454274); }
 let mut pc: u32 = 0x454274;
 loop { match pc {
 0x454274 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x5c2894u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  if cpu.cf { pc = 0x454294; continue; }
  pc = 0x45428a; continue;
 }
 0x45428a => {
  { let v: u32 = cpu.eax.wrapping_add(0x71b4u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.cf || cpu.zf) { pc = 0x4542dc; continue; }
  pc = 0x454294; continue;
 }
 0x454294 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47d16bu32; cpu.edx = v; }
  { let v = 0xc6u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47d150u32; cpu.push(v); }
  cpu.push(0x4542ac); f_00442884(cpu);
  { let v: u32 = 0x47d16bu32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0xc6u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47d180u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x4542ca); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x4542dc); f_0043e9ec(cpu);
  pc = 0x4542dc; continue;
 }
 0x4542dc => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x4542e8; continue; }
  pc = 0x4542e0; continue;
 }
 0x4542e0 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x454321; continue; }
  pc = 0x4542e8; continue;
 }
 0x4542e8 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 16u32); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 16u32); cpu.edx = v; }
  pc = 0x4542f2; continue;
 }
 0x4542f2 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax | 0x200u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { cpu.poll(); pc = 0x4542f2; continue; }
  pc = 0x454315; continue;
 }
 0x454315 => {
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
 0x454321 => {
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
pub fn f_00454330(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x454330); }
 let mut pc: u32 = 0x454330;
 loop { match pc {
 0x454330 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x5c2894u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  if cpu.cf { pc = 0x454350; continue; }
  pc = 0x454346; continue;
 }
 0x454346 => {
  { let v: u32 = cpu.eax.wrapping_add(0x71b4u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.cf || cpu.zf) { pc = 0x454398; continue; }
  pc = 0x454350; continue;
 }
 0x454350 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47d16bu32; cpu.edx = v; }
  { let v = 0xecu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47d150u32; cpu.push(v); }
  cpu.push(0x454368); f_00442884(cpu);
  { let v: u32 = 0x47d16bu32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0xecu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47d180u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x454386); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x454398); f_0043e9ec(cpu);
  pc = 0x454398; continue;
 }
 0x454398 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x4543a4; continue; }
  pc = 0x45439c; continue;
 }
 0x45439c => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x4543dd; continue; }
  pc = 0x4543a4; continue;
 }
 0x4543a4 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 16u32); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 16u32); cpu.edx = v; }
  pc = 0x4543ae; continue;
 }
 0x4543ae => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax | 0x200u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { cpu.poll(); pc = 0x4543ae; continue; }
  pc = 0x4543d1; continue;
 }
 0x4543d1 => {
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
 0x4543dd => {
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
pub fn f_004543ec(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4543ec); }
 let mut pc: u32 = 0x4543ec;
 loop { match pc {
 0x4543ec => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x5c2894u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  if cpu.cf { pc = 0x45440f; continue; }
  pc = 0x454405; continue;
 }
 0x454405 => {
  { let v: u32 = cpu.eax.wrapping_add(0x71b4u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.cf || cpu.zf) { pc = 0x454457; continue; }
  pc = 0x45440f; continue;
 }
 0x45440f => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47d16bu32; cpu.edx = v; }
  { let v = 0x114u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47d150u32; cpu.push(v); }
  cpu.push(0x454427); f_00442884(cpu);
  { let v: u32 = 0x47d16bu32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x114u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47d180u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x454445); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x454457); f_0043e9ec(cpu);
  pc = 0x454457; continue;
 }
 0x454457 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x454464); f_00454e58(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.edx); cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x454479); f_00454330(cpu);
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
pub fn f_00454488(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x454488); }
 let mut pc: u32 = 0x454488;
 loop { match pc {
 0x454488 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x5c2894u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  if cpu.cf { pc = 0x4544a7; continue; }
  pc = 0x45449d; continue;
 }
 0x45449d => {
  { let v: u32 = cpu.eax.wrapping_add(0x71b4u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.cf || cpu.zf) { pc = 0x4544ef; continue; }
  pc = 0x4544a7; continue;
 }
 0x4544a7 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47d16bu32; cpu.edx = v; }
  { let v = 0x130u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47d150u32; cpu.push(v); }
  cpu.push(0x4544bf); f_00442884(cpu);
  { let v: u32 = 0x47d16bu32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x130u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47d180u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x4544dd); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x4544ef); f_0043e9ec(cpu);
  pc = 0x4544ef; continue;
 }
 0x4544ef => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x4544fc); f_00454e58(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  cpu.push(0x454511); f_00454330(cpu);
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
pub fn f_004545b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4545b0); }
 let mut pc: u32 = 0x4545b0;
 loop { match pc {
 0x4545b0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x5c2894u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  if cpu.cf { pc = 0x4545cc; continue; }
  pc = 0x4545c2; continue;
 }
 0x4545c2 => {
  { let v: u32 = cpu.eax.wrapping_add(0x71b4u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.cf || cpu.zf) { pc = 0x454614; continue; }
  pc = 0x4545cc; continue;
 }
 0x4545cc => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47d16bu32; cpu.edx = v; }
  { let v = 0x166u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47d150u32; cpu.push(v); }
  cpu.push(0x4545e4); f_00442884(cpu);
  { let v: u32 = 0x47d16bu32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x166u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47d180u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x454602); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x454614); f_0043e9ec(cpu);
  pc = 0x454614; continue;
 }
 0x454614 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax | 0x200u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x10u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { cpu.poll(); pc = 0x454614; continue; }
  pc = 0x45462a; continue;
 }
 0x45462a => {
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
pub fn f_00454638(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x454638); }
 let mut pc: u32 = 0x454638;
 loop { match pc {
 0x454638 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x5c2894u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if cpu.cf { pc = 0x454654; continue; }
  pc = 0x45464a; continue;
 }
 0x45464a => {
  { let v: u32 = cpu.eax.wrapping_add(0x71b4u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.cf || cpu.zf) { pc = 0x45469c; continue; }
  pc = 0x454654; continue;
 }
 0x454654 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47d16bu32; cpu.edx = v; }
  { let v = 0x185u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47d150u32; cpu.push(v); }
  cpu.push(0x45466c); f_00442884(cpu);
  { let v: u32 = 0x47d16bu32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x185u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47d180u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x45468a); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45469c); f_0043e9ec(cpu);
  pc = 0x45469c; continue;
 }
 0x45469c => {
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x4546ad; continue; }
  pc = 0x4546a3; continue;
 }
 0x4546a3 => {
  { let v: u32 = 0x44u32.wrapping_add(cpu.ebx); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if !cpu.zf { pc = 0x4546d5; continue; }
  pc = 0x4546ad; continue;
 }
 0x4546ad => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x454714; continue; }
  pc = 0x4546b5; continue;
 }
 0x4546b5 => {
  { let v: u32 = cpu.esi; cpu.w32(0x44u32.wrapping_add(cpu.ebx), v); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x454714; continue; }
  pc = 0x4546c0; continue;
 }
 0x4546c0 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x4546c9); f_00455358(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { cpu.poll(); pc = 0x4546c0; continue; }
  pc = 0x4546d0; continue;
 }
 0x4546d0 => {
  pc = 0x454714; continue;
 }
 0x4546d5 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x4546dc); f_00440f70(cpu);
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x454700; continue; }
  pc = 0x4546e6; continue;
 }
 0x4546e6 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x454700; continue; }
  pc = 0x4546ea; continue;
 }
 0x4546ea => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x4546f3); f_00455358(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x4546e6; continue; }
  pc = 0x454700; continue;
 }
 0x454700 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x454714; continue; }
  pc = 0x454704; continue;
 }
 0x454704 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x45470d); f_00455358(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { cpu.poll(); pc = 0x454704; continue; }
  pc = 0x454714; continue;
 }
 0x454714 => {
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
pub fn f_00454720(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x454720); }
 let mut pc: u32 = 0x454720;
 loop { match pc {
 0x454720 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x5c2894u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if cpu.cf { pc = 0x45473a; continue; }
  pc = 0x454730; continue;
 }
 0x454730 => {
  { let v: u32 = cpu.eax.wrapping_add(0x71b4u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.cf || cpu.zf) { pc = 0x454782; continue; }
  pc = 0x45473a; continue;
 }
 0x45473a => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47d16bu32; cpu.edx = v; }
  { let v = 0x1c9u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47d150u32; cpu.push(v); }
  cpu.push(0x454752); f_00442884(cpu);
  { let v: u32 = 0x47d16bu32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x1c9u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47d180u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x454770); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x454782); f_0043e9ec(cpu);
  pc = 0x454782; continue;
 }
 0x454782 => {
  { let v: u32 = cpu.r16(0xau32.wrapping_add(cpu.ebx)) as i16 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x4547a9; continue; }
  pc = 0x45478d; continue;
 }
 0x45478d => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  pc = 0x45478f; continue;
 }
 0x45478f => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x4547a0; continue; }
  pc = 0x454796; continue;
 }
 0x454796 => {
  { let v: u32 = cpu.r16(0xau32.wrapping_add(cpu.edx)) as i16 as i32 as u32; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x4547a0; continue; }
  pc = 0x45479e; continue;
 }
 0x45479e => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  pc = 0x4547a0; continue;
 }
 0x4547a0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { cpu.poll(); pc = 0x45478f; continue; }
  pc = 0x4547a7; continue;
 }
 0x4547a7 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  pc = 0x4547a9; continue;
 }
 0x4547a9 => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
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
pub fn f_004547b8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4547b8); }
 let mut pc: u32 = 0x4547b8;
 loop { match pc {
 0x4547b8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x5c2894u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if cpu.cf { pc = 0x4547d2; continue; }
  pc = 0x4547c8; continue;
 }
 0x4547c8 => {
  { let v: u32 = cpu.eax.wrapping_add(0x71b4u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.cf || cpu.zf) { pc = 0x45481a; continue; }
  pc = 0x4547d2; continue;
 }
 0x4547d2 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47d16bu32; cpu.edx = v; }
  { let v = 0x1edu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47d150u32; cpu.push(v); }
  cpu.push(0x4547ea); f_00442884(cpu);
  { let v: u32 = 0x47d16bu32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x1edu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47d180u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x454808); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45481a); f_0043e9ec(cpu);
  pc = 0x45481a; continue;
 }
 0x45481a => {
  { let v: u32 = cpu.r16(0xau32.wrapping_add(cpu.ebx)) as i16 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x454847; continue; }
  pc = 0x45482a; continue;
 }
 0x45482a => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x454840; continue; }
  pc = 0x454831; continue;
 }
 0x454831 => {
  { let v: u32 = cpu.r16(0xau32.wrapping_add(cpu.eax)) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ebx); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x454840; continue; }
  pc = 0x45483e; continue;
 }
 0x45483e => {
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  pc = 0x454840; continue;
 }
 0x454840 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x45482a; continue; }
  pc = 0x454847; continue;
 }
 0x454847 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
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
pub fn f_00454854(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x454854); }
 let mut pc: u32 = 0x454854;
 loop { match pc {
 0x454854 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x5c2894u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if cpu.cf { pc = 0x45486e; continue; }
  pc = 0x454864; continue;
 }
 0x454864 => {
  { let v: u32 = cpu.eax.wrapping_add(0x71b4u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.cf || cpu.zf) { pc = 0x4548b6; continue; }
  pc = 0x45486e; continue;
 }
 0x45486e => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47d16bu32; cpu.edx = v; }
  { let v = 0x211u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47d150u32; cpu.push(v); }
  cpu.push(0x454886); f_00442884(cpu);
  { let v: u32 = 0x47d16bu32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x211u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47d180u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x4548a4); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x4548b6); f_0043e9ec(cpu);
  pc = 0x4548b6; continue;
 }
 0x4548b6 => {
  { let v: u32 = cpu.r16(0xeu32.wrapping_add(cpu.ebx)) as i16 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x4548dd; continue; }
  pc = 0x4548c1; continue;
 }
 0x4548c1 => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  pc = 0x4548c3; continue;
 }
 0x4548c3 => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x4548d4; continue; }
  pc = 0x4548ca; continue;
 }
 0x4548ca => {
  { let v: u32 = cpu.r16(0xeu32.wrapping_add(cpu.edx)) as i16 as i32 as u32; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x4548d4; continue; }
  pc = 0x4548d2; continue;
 }
 0x4548d2 => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  pc = 0x4548d4; continue;
 }
 0x4548d4 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { cpu.poll(); pc = 0x4548c3; continue; }
  pc = 0x4548db; continue;
 }
 0x4548db => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  pc = 0x4548dd; continue;
 }
 0x4548dd => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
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
pub fn f_004548ec(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4548ec); }
 let mut pc: u32 = 0x4548ec;
 loop { match pc {
 0x4548ec => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x5c2894u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if cpu.cf { pc = 0x454906; continue; }
  pc = 0x4548fc; continue;
 }
 0x4548fc => {
  { let v: u32 = cpu.eax.wrapping_add(0x71b4u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.cf || cpu.zf) { pc = 0x45494e; continue; }
  pc = 0x454906; continue;
 }
 0x454906 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47d16bu32; cpu.edx = v; }
  { let v = 0x235u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47d150u32; cpu.push(v); }
  cpu.push(0x45491e); f_00442884(cpu);
  { let v: u32 = 0x47d16bu32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x235u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47d180u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x45493c); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45494e); f_0043e9ec(cpu);
  pc = 0x45494e; continue;
 }
 0x45494e => {
  { let v: u32 = cpu.r16(0xeu32.wrapping_add(cpu.ebx)) as i16 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45497b; continue; }
  pc = 0x45495e; continue;
 }
 0x45495e => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x454974; continue; }
  pc = 0x454965; continue;
 }
 0x454965 => {
  { let v: u32 = cpu.r16(0xeu32.wrapping_add(cpu.eax)) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ebx); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x454974; continue; }
  pc = 0x454972; continue;
 }
 0x454972 => {
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  pc = 0x454974; continue;
 }
 0x454974 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x45495e; continue; }
  pc = 0x45497b; continue;
 }
 0x45497b => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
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
pub fn f_00454988(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x454988); }
 let mut pc: u32 = 0x454988;
 loop { match pc {
 0x454988 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4549a2; continue; }
  pc = 0x454992; continue;
 }
 0x454992 => {
  { let v: u32 = 0x1u32; cpu.edx = v; }
  pc = 0x454997; continue;
 }
 0x454997 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4549a2 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.poll(); pc = 0x454997; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00454ac0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x454ac0); }
 let mut pc: u32 = 0x454ac0;
 loop { match pc {
 0x454ac0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5c2894u32); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5c2898u32, v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x454af8; continue; }
  pc = 0x454ad6; continue;
 }
 0x454ad6 => {
  { let v: u32 = 0x47d1d0u32; cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = 0x7200u32; cpu.ecx = v; }
  cpu.push(0x454aea); f_00427ff8(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x5c2894u32, v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x454b39; continue; }
  pc = 0x454af3; continue;
 }
 0x454af3 => {
  { let v: u32 = cpu.r32(0x5c2894u32); cpu.eax = v; }
  pc = 0x454af8; continue;
 }
 0x454af8 => {
  { let v: u32 = cpu.eax; cpu.w32(0x5c2890u32, v); }
  { let v: u32 = 0x13u32; cpu.ecx = v; }
  { let v: u32 = 0x4cu32; cpu.edx = v; }
  pc = 0x454b07; continue;
 }
 0x454b07 => {
  { let v: u32 = cpu.r32(0x5c2894u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffb4u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.edx.wrapping_add(0x4cu32); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x13u32); cpu.ecx = v; }
  { cpu.sub32(cpu.edx, 0x7200u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x454b07; continue; }
  pc = 0x454b22; continue;
 }
 0x454b22 => {
  { let v: u32 = cpu.r32(0x5c2894u32); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x71b4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x454b39 => {
  { let v: u32 = 0x47d1dbu32; cpu.edx = v; }
  { let v: u32 = 0x7u32; cpu.eax = v; }
  cpu.push(0x454b48); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0x5c2894u32); cpu.eax = v; }
  cpu.poll(); pc = 0x454af8; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00454b50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x454b50); }
 let mut pc: u32 = 0x454b50;
 loop { match pc {
 0x454b50 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x5c2890u32); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x454bbb; continue; }
  pc = 0x454b65; continue;
 }
 0x454b65 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5c2890u32, v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x4cu32; cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.stos(4, true); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x454b85; continue; }
  pc = 0x454b83; continue;
 }
 0x454b83 => {
  { cpu.stos(1, true); }
  pc = 0x454b85; continue;
 }
 0x454b85 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = 0x201u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x5c2898u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5bb898u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c2898u32, v); }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x454bad; continue; }
  pc = 0x454ba3; continue;
 }
 0x454ba3 => {
  { let v: u32 = cpu.r32(0x5c2898u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5bb898u32, v); }
  pc = 0x454bad; continue;
 }
 0x454bad => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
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
 0x454bbb => {
  { let v: u32 = 0x47d1e3u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x454bca); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x454b65; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00454bcc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x454bcc); }
 let mut pc: u32 = 0x454bcc;
 loop { match pc {
 0x454bcc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x5c2894u32); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x454be8; continue; }
  pc = 0x454bde; continue;
 }
 0x454bde => {
  { let v: u32 = cpu.eax.wrapping_add(0x71b4u32); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.cf || cpu.zf) { pc = 0x454c30; continue; }
  pc = 0x454be8; continue;
 }
 0x454be8 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47d212u32; cpu.edx = v; }
  { let v = 0xd4u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47d1f7u32; cpu.push(v); }
  cpu.push(0x454c00); f_00442884(cpu);
  { let v: u32 = 0x47d212u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0xd4u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47d225u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x454c1e); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x454c30); f_0043e9ec(cpu);
  pc = 0x454c30; continue;
 }
 0x454c30 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x454c54; continue; }
  pc = 0x454c36; continue;
 }
 0x454c36 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  pc = 0x454c39; continue;
 }
 0x454c39 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if (cpu.sf != cpu.of) { pc = 0x454c54; continue; }
  pc = 0x454c40; continue;
 }
 0x454c40 => {
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if !cpu.zf { pc = 0x454c4c; continue; }
  pc = 0x454c44; continue;
 }
 0x454c44 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.esi)), cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x454c54; continue; }
  pc = 0x454c4c; continue;
 }
 0x454c4c => {
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x454c39; continue; }
  pc = 0x454c54; continue;
 }
 0x454c54 => {
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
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
pub fn f_00454c64(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x454c64); }
 let mut pc: u32 = 0x454c64;
 loop { match pc {
 0x454c64 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x5c2894u32); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x454c82; continue; }
  pc = 0x454c78; continue;
 }
 0x454c78 => {
  { let v: u32 = cpu.eax.wrapping_add(0x71b4u32); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.cf || cpu.zf) { pc = 0x454cca; continue; }
  pc = 0x454c82; continue;
 }
 0x454c82 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47d212u32; cpu.edx = v; }
  { let v = 0xfeu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47d1f7u32; cpu.push(v); }
  cpu.push(0x454c9a); f_00442884(cpu);
  { let v: u32 = 0x47d212u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0xfeu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47d225u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x454cb8); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x454cca); f_0043e9ec(cpu);
  pc = 0x454cca; continue;
 }
 0x454cca => {
  { let v: u32 = cpu.r32(0x5c2898u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c2898u32, v); }
  if (cpu.sf == cpu.of) { pc = 0x454d1f; continue; }
  pc = 0x454cd7; continue;
 }
 0x454cd7 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47d212u32; cpu.edx = v; }
  { let v = 0x103u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47d1f7u32; cpu.push(v); }
  cpu.push(0x454cef); f_00442884(cpu);
  { let v: u32 = 0x47d212u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x103u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47d225u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x454d0d); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x454d1f); f_0043e9ec(cpu);
  pc = 0x454d1f; continue;
 }
 0x454d1f => {
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x454d33; continue; }
  pc = 0x454d27; continue;
 }
 0x454d27 => {
  { cpu.sub32(cpu.ebx, cpu.esi); }
  if cpu.zf { pc = 0x454d4e; continue; }
  pc = 0x454d2b; continue;
 }
 0x454d2b => {
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { cpu.poll(); pc = 0x454d27; continue; }
  pc = 0x454d33; continue;
 }
 0x454d33 => {
  { let v: u32 = 0x47d23cu32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x454d42); f_0043e9ec(cpu);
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
 0x454d4e => {
  { let v: u32 = cpu.esi.wrapping_add(0x14u32); cpu.esi = v; }
  { let v: u32 = 0x47c974u32; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  cpu.push(0x454d5f); f_0044dcc0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x454d6a; continue; }
  pc = 0x454d63; continue;
 }
 0x454d63 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x454d6a); f_0044db30(cpu);
  pc = 0x454d6a; continue;
 }
 0x454d6a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x5c2890u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x5c2890u32, v); }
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
pub fn f_00454d41(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x454d41); }
 let mut pc: u32 = 0x454d41;
 loop { match pc {
 0x454d41 => {
  let t = cpu.r32(0x5eu32.wrapping_add(cpu.ebx)); cpu.push(0x454d44); cpu.call(t);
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
pub fn f_00454d88(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x454d88); }
 let mut pc: u32 = 0x454d88;
 loop { match pc {
 0x454d88 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x50u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = 0x80000000u32; cpu.ecx = v; }
  { let v: u32 = 0xffffffb0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0xffffffb0u32.wrapping_add(cpu.ebp); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffb0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffbcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffc0u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x454dee; continue; }
  pc = 0x454db2; continue;
 }
 0x454db2 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if (cpu.sf != cpu.of) { pc = 0x454dd9; continue; }
  pc = 0x454dbc; continue;
 }
 0x454dbc => {
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if !cpu.zf { pc = 0x454de6; continue; }
  pc = 0x454dc0; continue;
 }
 0x454dc0 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x454de6; continue; }
  pc = 0x454dca; continue;
 }
 0x454dca => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  cpu.push(0x454dd5); f_00454bcc(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  pc = 0x454de6; continue;
 }
 0x454dd9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  cpu.push(0x454de4); f_00454bcc(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  pc = 0x454de6; continue;
 }
 0x454de6 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { cpu.poll(); pc = 0x454db2; continue; }
  pc = 0x454dee; continue;
 }
 0x454dee => {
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
pub fn f_00454dfc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x454dfc); }
 let mut pc: u32 = 0x454dfc;
 loop { match pc {
 0x454dfc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  if cpu.zf { pc = 0x454e47; continue; }
  pc = 0x454e12; continue;
 }
 0x454e12 => {
  cpu.push(0x454e17); f_00440f70(cpu);
  { cpu.and32(cpu.edi, 0x10u32); }
  { let v: u32 = cpu.r16(0x4u32.wrapping_add(cpu.eax)) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r16(0x6u32.wrapping_add(cpu.eax)) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x454e3b; continue; }
  pc = 0x454e2b; continue;
 }
 0x454e2b => {
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.eax)) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x454e3b; continue;
 }
 0x454e3b => {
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
 0x454e47 => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  cpu.poll(); pc = 0x454e3b; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00454e58(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x454e58); }
 let mut pc: u32 = 0x454e58;
 loop { match pc {
 0x454e58 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x5c2894u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  if cpu.cf { pc = 0x454e78; continue; }
  pc = 0x454e6e; continue;
 }
 0x454e6e => {
  { let v: u32 = cpu.eax.wrapping_add(0x71b4u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.cf || cpu.zf) { pc = 0x454ec0; continue; }
  pc = 0x454e78; continue;
 }
 0x454e78 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47d212u32; cpu.edx = v; }
  { let v = 0x1e2u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47d1f7u32; cpu.push(v); }
  cpu.push(0x454e90); f_00442884(cpu);
  { let v: u32 = 0x47d212u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x1e2u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47d225u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x454eae); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x454ec0); f_0043e9ec(cpu);
  pc = 0x454ec0; continue;
 }
 0x454ec0 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x454ed3); f_00454dfc(cpu);
  { let v: u32 = cpu.r16(0xau32.wrapping_add(cpu.ebx)) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r16(0xeu32.wrapping_add(cpu.ebx)) as i16 as i32 as u32; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)).wrapping_add(cpu.ebx); cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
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
pub fn f_00454eec(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x454eec); }
 let mut pc: u32 = 0x454eec;
 loop { match pc {
 0x454eec => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x454f03); f_00454b50(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x454f51; continue; }
  pc = 0x454f09; continue;
 }
 0x454f09 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47d212u32; cpu.edx = v; }
  { let v = 0x1fcu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47d1f7u32; cpu.push(v); }
  cpu.push(0x454f21); f_00442884(cpu);
  { let v: u32 = 0x47d212u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x1fcu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47d225u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x454f3f); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x454f51); f_0043e9ec(cpu);
  pc = 0x454f51; continue;
 }
 0x454f51 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x3cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x48u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.edx | 0x200u32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4550c3; continue; }
  pc = 0x454f78; continue;
 }
 0x454f78 => {
  cpu.push(0x454f7d); f_00440f70(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.esi)) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x30u32.wrapping_add(cpu.ebx), v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.and32(cpu.edx, 0xffffu32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x34u32.wrapping_add(cpu.ebx), v); }
  if (cpu.sf == cpu.of) { pc = 0x454fdc; continue; }
  pc = 0x454f94; continue;
 }
 0x454f94 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47d212u32; cpu.edx = v; }
  { let v = 0x22au32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47d1f7u32; cpu.push(v); }
  cpu.push(0x454fac); f_00442884(cpu);
  { let v: u32 = 0x47d212u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x22au32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47d225u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x454fca); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x454fdc); f_0043e9ec(cpu);
  pc = 0x454fdc; continue;
 }
 0x454fdc => {
  { let v: u16 = cpu.r16(0xcu32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x28u32.wrapping_add(cpu.ebx), v); }
  { let v: u16 = cpu.r16(0xeu32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x2au32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x454ff3); f_0042e6f0(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x38u32.wrapping_add(cpu.ebx), v); }
  { let v: u16 = cpu.r16(0xeu32.wrapping_add(cpu.esi)); cpu.esi = (cpu.esi & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.esi & 0xffffu32; cpu.esi = v; }
  { let v: u32 = cpu.esi & 0x6u32; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x455023; continue; }
  pc = 0x455012; continue;
 }
 0x455012 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffff7fu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.ebx), v); }
  pc = 0x455082; continue;
 }
 0x455023 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x455079; continue; }
  pc = 0x45502e; continue;
 }
 0x45502e => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47d212u32; cpu.edx = v; }
  { let v = 0x23fu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47d1f7u32; cpu.push(v); }
  cpu.push(0x455046); f_00442884(cpu);
  { let v: u32 = 0x47d212u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x23fu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47d225u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x455064); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x455076); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  pc = 0x455079; continue;
 }
 0x455079 => {
  { let v: u32 = cpu.eax | 0x80u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.ebx), v); }
  pc = 0x455082; continue;
 }
 0x455082 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x455099); f_00454dfc(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edi)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.edi, 16u32); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  pc = 0x4550b5; continue;
 }
 0x4550b5 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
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
 0x4550c3 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edi)); cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.edi, 16u32); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  cpu.poll(); pc = 0x4550b5; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004550d8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4550d8); }
 let mut pc: u32 = 0x4550d8;
 loop { match pc {
 0x4550d8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x28u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x5c2894u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  if cpu.cf { pc = 0x4550ff; continue; }
  pc = 0x4550f5; continue;
 }
 0x4550f5 => {
  { let v: u32 = cpu.eax.wrapping_add(0x71b4u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.cf || cpu.zf) { pc = 0x455147; continue; }
  pc = 0x4550ff; continue;
 }
 0x4550ff => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47d212u32; cpu.edx = v; }
  { let v = 0x26au32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47d1f7u32; cpu.push(v); }
  cpu.push(0x455117); f_00442884(cpu);
  { let v: u32 = 0x47d212u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x26au32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47d225u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x455135); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x455147); f_0043e9ec(cpu);
  pc = 0x455147; continue;
 }
 0x455147 => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.zf { pc = 0x455180; continue; }
  pc = 0x45514e; continue;
 }
 0x45514e => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx & 0xbfu32; cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.edi & 0xbfu32; cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x24u32); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.ecx); }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  if cpu.zf { pc = 0x4552f8; continue; }
  pc = 0x45517e; continue;
 }
 0x45517e => {
  pc = 0x455189; continue;
 }
 0x455180 => {
  { let v: u32 = 0x24u32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x455189; continue;
 }
 0x455189 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x45519a); f_00454dfc(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x4551ad); f_00454dfc(cpu);
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x4551c1; continue; }
  pc = 0x4551b1; continue;
 }
 0x4551b1 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x30u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x34u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x38u32.wrapping_add(cpu.ebx), v); }
  pc = 0x4552cb; continue;
 }
 0x4551c1 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  cpu.push(0x4551c8); f_00440f70(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.esi)) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x30u32.wrapping_add(cpu.ebx), v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.and32(cpu.edx, 0xffffu32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x34u32.wrapping_add(cpu.ebx), v); }
  if (cpu.sf == cpu.of) { pc = 0x455227; continue; }
  pc = 0x4551df; continue;
 }
 0x4551df => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47d212u32; cpu.edx = v; }
  { let v = 0x285u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47d1f7u32; cpu.push(v); }
  cpu.push(0x4551f7); f_00442884(cpu);
  { let v: u32 = 0x47d212u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x285u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47d225u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x455215); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x455227); f_0043e9ec(cpu);
  pc = 0x455227; continue;
 }
 0x455227 => {
  { let v: u16 = cpu.r16(0xcu32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x28u32.wrapping_add(cpu.ebx), v); }
  { let v: u16 = cpu.r16(0xeu32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x2au32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x45523e); f_0042e6f0(cpu);
  { let v: u16 = cpu.r16(0xeu32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x6u32; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x455266; continue; }
  pc = 0x455255; continue;
 }
 0x455255 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffff7fu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4552c5; continue;
 }
 0x455266 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x4552b9; continue; }
  pc = 0x455271; continue;
 }
 0x455271 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47d212u32; cpu.edx = v; }
  { let v = 0x29du32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47d1f7u32; cpu.push(v); }
  cpu.push(0x455289); f_00442884(cpu);
  { let v: u32 = 0x47d212u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x29du32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47d225u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x4552a7); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x4552b9); f_0043e9ec(cpu);
  pc = 0x4552b9; continue;
 }
 0x4552b9 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax | 0x80u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4552c5; continue;
 }
 0x4552c5 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x38u32.wrapping_add(cpu.ebx), v); }
  pc = 0x4552cb; continue;
 }
 0x4552cb => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax | 0x200u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x3cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)).wrapping_add(cpu.eax); cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)).wrapping_add(cpu.eax); cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  pc = 0x4552f8; continue;
 }
 0x4552f8 => {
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
pub fn f_00455304(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455304); }
 let mut pc: u32 = 0x455304;
 loop { match pc {
 0x455304 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45531c; continue; }
  pc = 0x45530b; continue;
 }
 0x45530b => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.edx | 0x200u32; cpu.edx = v; }
  cpu.push(0x45531c); f_004550d8(cpu);
  pc = 0x45531c; continue;
 }
 0x45531c => {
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
pub fn f_00455328(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455328); }
 let mut pc: u32 = 0x455328;
 loop { match pc {
 0x455328 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0xffffe380u32; cpu.eax = v; }
  pc = 0x455330; continue;
 }
 0x455330 => {
  { let v: u32 = cpu.r32(0x5c2894u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x7224u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.ecx | 0x200u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x7224u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = cpu.add32(cpu.eax, 0x13u32); cpu.eax = v; }
  if !cpu.zf { cpu.poll(); pc = 0x455330; continue; }
  pc = 0x45534f; continue;
 }
 0x45534f => {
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
pub fn f_00455358(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455358); }
 let mut pc: u32 = 0x455358;
 loop { match pc {
 0x455358 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x45536d); f_004550d8(cpu);
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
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
pub fn f_00455378(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455378); }
 let mut pc: u32 = 0x455378;
 loop { match pc {
 0x455378 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = 0x47d1a0u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  cpu.push(0x45538f); f_00454eec(cpu);
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x2cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x30u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x34u32.wrapping_add(cpu.edx), v); }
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
pub fn f_004553a8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4553a8); }
 let mut pc: u32 = 0x4553a8;
 loop { match pc {
 0x4553a8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = 0x47d1b8u32; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  cpu.push(0x4553bb); f_00454eec(cpu);
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x30u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x34u32.wrapping_add(cpu.edx), v); }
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
pub fn f_004553d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4553d0); }
 let mut pc: u32 = 0x4553d0;
 loop { match pc {
 0x4553d0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.ebx)), 0x2u32); }
  if !cpu.zf { pc = 0x4553f4; continue; }
  pc = 0x4553dd; continue;
 }
 0x4553dd => {
  { let v: u32 = cpu.r32(0x5c28b4u32); cpu.eax = v; }
  cpu.push(0x4553e7); f_00440f70(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  pc = 0x4553ea; continue;
 }
 0x4553ea => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4553f4 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x4553fc); f_00440f70(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  cpu.poll(); pc = 0x4553ea; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00455404(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455404); }
 let mut pc: u32 = 0x455404;
 loop { match pc {
 0x455404 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x5c28b0u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5bb8a0u32); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5c28b0u32, v); }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x45542d; continue; }
  pc = 0x455421; continue;
 }
 0x455421 => {
  { let v: u32 = cpu.r32(0x5c28b0u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5bb8a0u32, v); }
  pc = 0x45542d; continue;
 }
 0x45542d => {
  { let v: u32 = cpu.r32(0x5c28acu32); cpu.edx = v; }
  { let v: u32 = 0xffffffb8u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  pc = 0x45543d; continue;
 }
 0x45543d => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x455467; continue; }
  pc = 0x455444; continue;
 }
 0x455444 => {
  { let v: u32 = cpu.eax.wrapping_add(0xc0u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x45543d; continue; }
  pc = 0x45544d; continue;
 }
 0x45544d => {
  { let v: u32 = 0x47d760u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x45545c); f_0043e9ec(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x455467 => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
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
pub fn f_00455441(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455441); }
 let mut pc: u32 = 0x455441;
 loop { match pc {
 0x45543d => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x455467; continue; }
  pc = 0x455444; continue;
 }
 0x455441 => {
  { let v: u8 = cpu.shl8(cpu.r8(0xffffff81u32.wrapping_add(cpu.ebx)), (cpu.ecx & 0xff)); cpu.w8(0xffffff81u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.rol8((cpu.eax as u8), 0u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x45543d; continue; }
  pc = 0x45544d; continue;
 }
 0x455444 => {
  { let v: u32 = cpu.eax.wrapping_add(0xc0u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x45543d; continue; }
  pc = 0x45544d; continue;
 }
 0x45544d => {
  { let v: u32 = 0x47d760u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x45545c); f_0043e9ec(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x455467 => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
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
pub fn f_00455454(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455454); }
 let mut pc: u32 = 0x455454;
 loop { match pc {
 0x455454 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.add8((cpu.eax as u8), ((cpu.ecx >> 8) as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  {  }
  { let a = cpu.ebp; let b = cpu.eax; { let v: u32 = b; cpu.ebp = v; } { let v: u32 = a; cpu.eax = v; } }
  cpu.call(0x45545a); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045547c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45547c); }
 let mut pc: u32 = 0x45547c;
 loop { match pc {
 0x45547c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.r32(0xb4u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x4554cb; continue; }
  pc = 0x455492; continue;
 }
 0x455492 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5c28acu32); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x45549d; continue;
 }
 0x45549d => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 3u32); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0xb8u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ecx.wrapping_mul(8)))); }
  if cpu.zf { pc = 0x4554bd; continue; }
  pc = 0x4554b2; continue;
 }
 0x4554b2 => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x48u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x45549d; continue; }
  pc = 0x4554b8; continue;
 }
 0x4554b8 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x4554cb; continue;
 }
 0x4554bd => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0xb8u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ecx.wrapping_mul(8)), v); }
  pc = 0x4554cb; continue;
 }
 0x4554cb => {
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x455546; continue; }
  pc = 0x4554d9; continue;
 }
 0x4554d9 => {
  { let v: u32 = cpu.r32(0x5c28acu32); cpu.ecx = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x4554e1; continue;
 }
 0x4554e1 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 3u32); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0xb4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(8)))); }
  if cpu.zf { pc = 0x4554fe; continue; }
  pc = 0x4554f6; continue;
 }
 0x4554f6 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x48u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x4554e1; continue; }
  pc = 0x4554fc; continue;
 }
 0x4554fc => {
  pc = 0x455532; continue;
 }
 0x4554fe => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = cpu.eax; cpu.w32(0xb4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(8)), v); }
  if !cpu.zf { pc = 0x455512; continue; }
  pc = 0x45550b; continue;
 }
 0x45550b => {
  { let v: u32 = 0x2u32; cpu.eax = v; }
  pc = 0x455517; continue;
 }
 0x455512 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x455517; continue;
 }
 0x455517 => {
  { let v: u32 = cpu.r32(0x5c28acu32); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xbcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(8)), v); }
  { let v: u32 = cpu.r32(0x5c28acu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(8))); cpu.eax = v; }
  cpu.push(0x455532); f_0045c8f4(cpu);
  pc = 0x455532; continue;
 }
 0x455532 => {
  { cpu.sub32(cpu.ebx, 0x48u32); }
  if (cpu.sf != cpu.of) { pc = 0x455546; continue; }
  pc = 0x455537; continue;
 }
 0x455537 => {
  { let v: u32 = 0x47d77au32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x455546); f_0043e9ec(cpu);
  pc = 0x455546; continue;
 }
 0x455546 => {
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
pub fn f_00455554(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455554); }
 let mut pc: u32 = 0x455554;
 loop { match pc {
 0x455554 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x455569); f_0045547c(cpu);
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0xc0u32; cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.stos(4, true); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x455581; continue; }
  pc = 0x45557f; continue;
 }
 0x45557f => {
  { cpu.stos(1, true); }
  pc = 0x455581; continue;
 }
 0x455581 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.dec32(cpu.r32(0x5c28b0u32)); cpu.w32(0x5c28b0u32, v); }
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
pub fn f_0045559c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45559c); }
 let mut pc: u32 = 0x45559c;
 loop { match pc {
 0x45559c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x5c28acu32); cpu.ebx = v; }
  { let v: u32 = 0xffffffb8u32; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  pc = 0x4555b0; continue;
 }
 0x4555b0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x4555bb; continue; }
  pc = 0x4555b7; continue;
 }
 0x4555b7 => {
  { cpu.sub32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.edi))); }
  if cpu.zf { pc = 0x4555c6; continue; }
  pc = 0x4555bb; continue;
 }
 0x4555bb => {
  { let v: u32 = cpu.edi.wrapping_add(0xc0u32); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x4555b0; continue; }
  pc = 0x4555c4; continue;
 }
 0x4555c4 => {
  pc = 0x4555f5; continue;
 }
 0x4555c6 => {
  { let v: u32 = cpu.edi; cpu.ebx = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x4555d1); f_0045547c(cpu);
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0xc0u32; cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.stos(4, true); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x4555e9; continue; }
  pc = 0x4555e7; continue;
 }
 0x4555e7 => {
  { cpu.stos(1, true); }
  pc = 0x4555e9; continue;
 }
 0x4555e9 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.dec32(cpu.r32(0x5c28b0u32)); cpu.w32(0x5c28b0u32, v); }
  pc = 0x4555f5; continue;
 }
 0x4555f5 => {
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
pub fn f_00455604(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455604); }
 let mut pc: u32 = 0x455604;
 loop { match pc {
 0x455604 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0xffffffb8u32; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x5c28acu32); cpu.ebx = v; }
  pc = 0x455616; continue;
 }
 0x455616 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if cpu.zf { pc = 0x45564b; continue; }
  pc = 0x45561e; continue;
 }
 0x45561e => {
  { cpu.sub32(cpu.eax, 0x7u32); }
  if cpu.zf { pc = 0x45564b; continue; }
  pc = 0x455623; continue;
 }
 0x455623 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45562d; continue; }
  pc = 0x455627; continue;
 }
 0x455627 => {
  { let v: u32 = cpu.dec32(cpu.r32(0x5c28b0u32)); cpu.w32(0x5c28b0u32, v); }
  pc = 0x45562d; continue;
 }
 0x45562d => {
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0xc0u32; cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.stos(4, true); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x455645; continue; }
  pc = 0x455643; continue;
 }
 0x455643 => {
  { cpu.stos(1, true); }
  pc = 0x455645; continue;
 }
 0x455645 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  pc = 0x45564b; continue;
 }
 0x45564b => {
  { let v: u32 = cpu.ebx.wrapping_add(0xc0u32); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  if !cpu.zf { cpu.poll(); pc = 0x455616; continue; }
  pc = 0x455654; continue;
 }
 0x455654 => {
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
pub fn f_00455660(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455660); }
 let mut pc: u32 = 0x455660;
 loop { match pc {
 0x455660 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0xffffffb8u32; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x5c28acu32); cpu.ebx = v; }
  pc = 0x455672; continue;
 }
 0x455672 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if cpu.zf { pc = 0x45567f; continue; }
  pc = 0x45567a; continue;
 }
 0x45567a => {
  { cpu.sub32(cpu.eax, 0x7u32); }
  if !cpu.zf { pc = 0x4556a3; continue; }
  pc = 0x45567f; continue;
 }
 0x45567f => {
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0xc0u32; cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.stos(4, true); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x455697; continue; }
  pc = 0x455695; continue;
 }
 0x455695 => {
  { cpu.stos(1, true); }
  pc = 0x455697; continue;
 }
 0x455697 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.dec32(cpu.r32(0x5c28b0u32)); cpu.w32(0x5c28b0u32, v); }
  pc = 0x4556a3; continue;
 }
 0x4556a3 => {
  { let v: u32 = cpu.ebx.wrapping_add(0xc0u32); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  if !cpu.zf { cpu.poll(); pc = 0x455672; continue; }
  pc = 0x4556ac; continue;
 }
 0x4556ac => {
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
pub fn f_004556b8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4556b8); }
 let mut pc: u32 = 0x4556b8;
 loop { match pc {
 0x4556b8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  cpu.push(0x4556d6); f_00455404(cpu);
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x4556e4); f_004553d0(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x1cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xb0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xacu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xa4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xa8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045572c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45572c); }
 let mut pc: u32 = 0x45572c;
 loop { match pc {
 0x45572c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  cpu.push(0x45573c); f_00455404(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = 0xc0u32; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x455754; continue; }
  pc = 0x455752; continue;
 }
 0x455752 => {
  { cpu.movs(1, true); }
  pc = 0x455754; continue;
 }
 0x455754 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x45575c); f_004553d0(cpu);
  { let v: u32 = cpu.dec32(cpu.r32(0xa8u32.wrapping_add(cpu.ebx))); cpu.w32(0xa8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if !cpu.zf { pc = 0x45579e; continue; }
  pc = 0x45576b; continue;
 }
 0x45576b => {
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx & 0xffffff3fu32; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0xfu32); }
  if cpu.zf { pc = 0x455790; continue; }
  pc = 0x455781; continue;
 }
 0x455781 => {
  { let v: u32 = 0x47d7cau32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x455790); f_0043e9ec(cpu);
  pc = 0x455790; continue;
 }
 0x455790 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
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
 0x45579e => {
  { let v: u32 = 0x47d796u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x4557ad); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.poll(); pc = 0x45576b; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004557b4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4557b4); }
 let mut pc: u32 = 0x4557b4;
 loop { match pc {
 0x4557b4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x5c28a8u32); cpu.edx = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.ebx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  if cpu.zf { pc = 0x455849; continue; }
  pc = 0x4557d1; continue;
 }
 0x4557d1 => {
  { let v: u32 = cpu.r32(0x5c28a4u32); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 2u32); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if cpu.zf { pc = 0x455827; continue; }
  pc = 0x4557df; continue;
 }
 0x4557df => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47d846u32; cpu.edx = v; }
  { let v = 0x187u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47d82bu32; cpu.push(v); }
  cpu.push(0x4557f7); f_00442884(cpu);
  { let v: u32 = 0x47d846u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x187u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47d858u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x455815); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x455827); f_0043e9ec(cpu);
  pc = 0x455827; continue;
 }
 0x455827 => {
  { let v: u32 = cpu.r32(0x5c28acu32); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x3600u32; cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.stos(4, true); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x455843; continue; }
  pc = 0x455841; continue;
 }
 0x455841 => {
  { cpu.stos(1, true); }
  pc = 0x455843; continue;
 }
 0x455843 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x4558b2; continue;
 }
 0x455849 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x33340018u32; cpu.edx = v; }
  cpu.push(0x455855); f_0045d950(cpu);
  { let v: u32 = 0x47d800u32; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c28b4u32, v); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = 0x21u32; cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.edi, 2u32); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x5c28a4u32, v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x45587a); f_00427ff8(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x5c28a8u32, v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45595b; continue; }
  pc = 0x455887; continue;
 }
 0x455887 => {
  { let v: u32 = 0x47d811u32; cpu.eax = v; }
  { let v: u32 = 0x21u32; cpu.edx = v; }
  { let v: u32 = 0x3600u32; cpu.ecx = v; }
  cpu.push(0x45589b); f_00427ff8(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x5c28acu32, v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x455947; continue; }
  pc = 0x4558a8; continue;
 }
 0x4558a8 => {
  { let v: u32 = 0x45559cu32; cpu.eax = v; }
  cpu.push(0x4558b2); f_0045ca60(cpu);
  pc = 0x4558b2; continue;
 }
 0x4558b2 => {
  { let v: u32 = 0x47d86fu32; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x4558be); f_0043d5d0(cpu);
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x4558cd); f_0046495d(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x455936; continue; }
  pc = 0x4558d9; continue;
 }
 0x4558d9 => {
  { cpu.sub32(cpu.esi, cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { pc = 0x455925; continue; }
  pc = 0x4558de; continue;
 }
 0x4558de => {
  { let v: u32 = cpu.r32(0x5c28a4u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5c28a8u32); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x4558f4); f_0046495d(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x455914; continue; }
  pc = 0x4558fc; continue;
 }
 0x4558fc => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x455905); f_00464915(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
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
 0x455914 => {
  { let v: u32 = 0x47d86fu32; cpu.edx = v; }
  { let v: u32 = 0x5u32; cpu.eax = v; }
  cpu.push(0x455923); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x4558fc; continue;
 }
 0x455925 => {
  { let v: u32 = 0x47d86fu32; cpu.edx = v; }
  { let v: u32 = 0x5u32; cpu.eax = v; }
  cpu.push(0x455934); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x4558de; continue;
 }
 0x455936 => {
  { let v: u32 = 0x47d86fu32; cpu.edx = v; }
  { let v: u32 = 0x5u32; cpu.eax = v; }
  cpu.push(0x455945); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x4558d9; continue;
 }
 0x455947 => {
  { let v: u32 = 0x47d818u32; cpu.edx = v; }
  { let v: u32 = 0x7u32; cpu.eax = v; }
  cpu.push(0x455956); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x4558a8; continue;
 }
 0x45595b => {
  { let v: u32 = 0x47d809u32; cpu.edx = v; }
  { let v: u32 = 0x7u32; cpu.eax = v; }
  cpu.push(0x45596a); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x455887; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00455970(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455970); }
 let mut pc: u32 = 0x455970;
 loop { match pc {
 0x455970 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x5c28a8u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x5c28a4u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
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
pub fn f_0045598c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45598c); }
 let mut pc: u32 = 0x45598c;
 loop { match pc {
 0x45598c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x5c28acu32); cpu.esi = v; }
  { let v: u32 = 0x3600u32; cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x4559af; continue; }
  pc = 0x4559ad; continue;
 }
 0x4559ad => {
  { cpu.movs(1, true); }
  pc = 0x4559af; continue;
 }
 0x4559af => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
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
pub fn f_004559bc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4559bc); }
 let mut pc: u32 = 0x4559bc;
 loop { match pc {
 0x4559bc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { cpu.sub32(cpu.eax, 0xe6u32); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  if (!cpu.cf && !cpu.zf) { pc = 0x457760; continue; }
  pc = 0x4559d9; continue;
 }
 0x4559d9 => {
  { let v: u32 = cpu.r32(0x47d280u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.edx = v; }
  cpu.poll(); pc = cpu.edx; continue;
 }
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
pub fn f_004559e2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4559e2); }
 let mut pc: u32 = 0x4559e2;
 loop { match pc {
 0x4559e2 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x4559e9); f_004609b0(cpu);
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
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
pub fn f_004559fa(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4559fa); }
 let mut pc: u32 = 0x4559fa;
 loop { match pc {
 0x4559fa => {
  cpu.push(0x4559ff); f_00460634(cpu);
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
pub fn f_00455a0d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455a0d); }
 let mut pc: u32 = 0x455a0d;
 loop { match pc {
 0x455a0d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x455a14); f_00460bac(cpu);
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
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
pub fn f_00455a25(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455a25); }
 let mut pc: u32 = 0x455a25;
 loop { match pc {
 0x455a25 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x455a2c); f_00460950(cpu);
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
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
pub fn f_00455a3d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455a3d); }
 let mut pc: u32 = 0x455a3d;
 loop { match pc {
 0x455a3d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  cpu.push(0x455a4a); f_00463ae4(cpu);
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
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
pub fn f_00455a5b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455a5b); }
 let mut pc: u32 = 0x455a5b;
 loop { match pc {
 0x455a5b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x455a6d); f_00461528(cpu);
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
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
pub fn f_00455a7e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455a7e); }
 let mut pc: u32 = 0x455a7e;
 loop { match pc {
 0x455a7e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x455a85); f_00460fa8(cpu);
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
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
pub fn f_00455a96(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455a96); }
 let mut pc: u32 = 0x455a96;
 loop { match pc {
 0x455a96 => {
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = 0x1au32; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5c9068u32, v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  cpu.push(0x455aad); f_0045e708(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xffffffe8u32); cpu.esp = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x87u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  cpu.push(0x455ae0); f_00428be8(cpu);
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5c9068u32, v); }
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
pub fn f_00455af9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455af9); }
 let mut pc: u32 = 0x455af9;
 loop { match pc {
 0x455af9 => {
  { let v: u32 = 0xfffffffeu32; cpu.eax = v; }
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
pub fn f_00455b0a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455b0a); }
 let mut pc: u32 = 0x455b0a;
 loop { match pc {
 0x455b0a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x455b11); f_00462b08(cpu);
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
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
pub fn f_00455b22(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455b22); }
 let mut pc: u32 = 0x455b22;
 loop { match pc {
 0x455b22 => {
  { let v: u32 = cpu.esp.wrapping_add(0xffffffecu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  cpu.push(0x455b54); f_0042ca6c(cpu);
  { let v: u32 = 0xfffffff8u32; cpu.eax = v; }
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
pub fn f_00455b65(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455b65); }
 let mut pc: u32 = 0x455b65;
 loop { match pc {
 0x455b65 => {
  { let v: u32 = cpu.esp.wrapping_add(0xffffffecu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  cpu.push(0x455b97); f_0042ca14(cpu);
  { let v: u32 = 0xfffffff8u32; cpu.eax = v; }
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
pub fn f_00455ba8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455ba8); }
 let mut pc: u32 = 0x455ba8;
 loop { match pc {
 0x455ba8 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  cpu.push(0x455bd0); f_00461818(cpu);
  { let v: u32 = 0xfffffffcu32; cpu.eax = v; }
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
pub fn f_00455be1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455be1); }
 let mut pc: u32 = 0x455be1;
 loop { match pc {
 0x455be1 => {
  { let v: u32 = cpu.esp.wrapping_add(0xffffffecu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  cpu.push(0x455c13); f_0042cac4(cpu);
  { let v: u32 = 0xfffffff8u32; cpu.eax = v; }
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
pub fn f_00455c24(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455c24); }
 let mut pc: u32 = 0x455c24;
 loop { match pc {
 0x455c24 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x5c28a0u32, v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x47d8d8u32; cpu.push(v); }
  cpu.push(0x455c37); f_00442884(cpu);
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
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
pub fn f_00455c4b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455c4b); }
 let mut pc: u32 = 0x455c4b;
 loop { match pc {
 0x455c4b => {
  cpu.push(0x455c50); f_00464394(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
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
pub fn f_00455c60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455c60); }
 let mut pc: u32 = 0x455c60;
 loop { match pc {
 0x455c60 => {
  cpu.push(0x455c65); f_004643bc(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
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
pub fn f_00455c75(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455c75); }
 let mut pc: u32 = 0x455c75;
 loop { match pc {
 0x455c75 => {
  cpu.push(0x455c7a); f_00464380(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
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
pub fn f_00455c8a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455c8a); }
 let mut pc: u32 = 0x455c8a;
 loop { match pc {
 0x455c8a => {
  cpu.push(0x455c8f); f_0046436c(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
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
pub fn f_00455c9f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455c9f); }
 let mut pc: u32 = 0x455c9f;
 loop { match pc {
 0x455c9f => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x455cb8); f_004640e4(cpu);
  { let v: u32 = 0xfffffffeu32; cpu.eax = v; }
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
pub fn f_00455cc9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455cc9); }
 let mut pc: u32 = 0x455cc9;
 loop { match pc {
 0x455cc9 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x455ce2); f_00463f60(cpu);
  { let v: u32 = 0xfffffffeu32; cpu.eax = v; }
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
pub fn f_00455cf3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455cf3); }
 let mut pc: u32 = 0x455cf3;
 loop { match pc {
 0x455cf3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x455cfa); f_00463f48(cpu);
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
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
pub fn f_00455d0b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455d0b); }
 let mut pc: u32 = 0x455d0b;
 loop { match pc {
 0x455d0b => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x455d24); f_00463f38(cpu);
  { let v: u32 = 0xfffffffeu32; cpu.eax = v; }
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
pub fn f_00455d35(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455d35); }
 let mut pc: u32 = 0x455d35;
 loop { match pc {
 0x455d35 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x455d4e); f_00463f28(cpu);
  { let v: u32 = 0xfffffffeu32; cpu.eax = v; }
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
pub fn f_00455d5f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455d5f); }
 let mut pc: u32 = 0x455d5f;
 loop { match pc {
 0x455d5f => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0xfffffff4u32); cpu.ebx = v; }
  cpu.push(0x455d82); f_00463d3c(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0xfffffffdu32; cpu.eax = v; }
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
pub fn f_00455d95(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455d95); }
 let mut pc: u32 = 0x455d95;
 loop { match pc {
 0x455d95 => {
  { let v: u32 = cpu.esp.wrapping_add(0xffffffecu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xffffffffu32; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  cpu.push(0x455dcb); f_00463b88(cpu);
  { let v: u32 = 0xfffffffbu32; cpu.eax = v; }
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
pub fn f_00455ddc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455ddc); }
 let mut pc: u32 = 0x455ddc;
 loop { match pc {
 0x455ddc => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x455dec); f_00463b20(cpu);
  { let v: u32 = 0xfffffffeu32; cpu.eax = v; }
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
pub fn f_00455dfd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455dfd); }
 let mut pc: u32 = 0x455dfd;
 loop { match pc {
 0x455dfd => {
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  cpu.push(0x455e08); f_00463aac(cpu);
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
pub fn f_00455e16(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455e16); }
 let mut pc: u32 = 0x455e16;
 loop { match pc {
 0x455e16 => {
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  cpu.push(0x455e21); f_00463a24(cpu);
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
pub fn f_00455e2f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455e2f); }
 let mut pc: u32 = 0x455e2f;
 loop { match pc {
 0x455e2f => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x455e3f); f_004639a8(cpu);
  { let v: u32 = 0xfffffffeu32; cpu.eax = v; }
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
pub fn f_00455e50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455e50); }
 let mut pc: u32 = 0x455e50;
 loop { match pc {
 0x455e50 => {
  cpu.push(0x455e55); f_00463994(cpu);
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
pub fn f_00455e63(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455e63); }
 let mut pc: u32 = 0x455e63;
 loop { match pc {
 0x455e63 => {
  cpu.push(0x455e68); f_0046397c(cpu);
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
pub fn f_00455e76(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455e76); }
 let mut pc: u32 = 0x455e76;
 loop { match pc {
 0x455e76 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x455e7d); f_00463924(cpu);
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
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
pub fn f_00455e8e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455e8e); }
 let mut pc: u32 = 0x455e8e;
 loop { match pc {
 0x455e8e => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  cpu.push(0x455eb5); f_004638cc(cpu);
  { let v: u32 = 0xfffffffcu32; cpu.eax = v; }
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
pub fn f_00455ec6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455ec6); }
 let mut pc: u32 = 0x455ec6;
 loop { match pc {
 0x455ec6 => {
  cpu.push(0x455ecb); f_004638b8(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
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
pub fn f_00455edb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455edb); }
 let mut pc: u32 = 0x455edb;
 loop { match pc {
 0x455edb => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x455ee2); f_004638a0(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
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
pub fn f_00455ef2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455ef2); }
 let mut pc: u32 = 0x455ef2;
 loop { match pc {
 0x455ef2 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  cpu.push(0x455efa); f_00463814(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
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
pub fn f_00455f0a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455f0a); }
 let mut pc: u32 = 0x455f0a;
 loop { match pc {
 0x455f0a => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  cpu.push(0x455f12); f_004637e4(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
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
pub fn f_00455f22(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455f22); }
 let mut pc: u32 = 0x455f22;
 loop { match pc {
 0x455f22 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x455f29); f_004637cc(cpu);
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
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
pub fn f_00455f3a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455f3a); }
 let mut pc: u32 = 0x455f3a;
 loop { match pc {
 0x455f3a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x455f41); f_004637b4(cpu);
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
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
pub fn f_00455f52(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455f52); }
 let mut pc: u32 = 0x455f52;
 loop { match pc {
 0x455f52 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x455f59); f_0046379c(cpu);
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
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
pub fn f_00455f6a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455f6a); }
 let mut pc: u32 = 0x455f6a;
 loop { match pc {
 0x455f6a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  cpu.push(0x455f77); f_00463764(cpu);
  { let v: u32 = 0xfffffffdu32; cpu.eax = v; }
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
