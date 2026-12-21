#![allow(warnings)]
use recomp_runtime::Cpu;
use super::*;

pub fn f_0045b0a6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45b0a6); }
 let mut pc: u32 = 0x45b0a6;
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
 0x45b0a6 => {
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 2u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ebx); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 6u32); cpu.edx = v; }
  { let v: u32 = 0xb84u32.wrapping_add(cpu.esi).wrapping_add(cpu.edx.wrapping_mul(1)); cpu.eax = v; }
  cpu.push(0x45b0bc); f_0045a8a8(cpu);
  pc = 0x45b11a; continue;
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
pub fn f_0045b0c1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45b0c1); }
 let mut pc: u32 = 0x45b0c1;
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
 0x45b0c1 => {
  { cpu.sub32(cpu.r32(0xb94u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(8))), 0x3u32); }
  if cpu.zf { pc = 0x45b11a; continue; }
  pc = 0x45b0cb; continue;
 }
 0x45b0cb => {
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 2u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ebx); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 6u32); cpu.edx = v; }
  { let v: u32 = 0xb84u32.wrapping_add(cpu.esi).wrapping_add(cpu.edx.wrapping_mul(1)); cpu.eax = v; }
  cpu.push(0x45b0e1); f_0044f4d0(cpu);
  pc = 0x45b11a; continue;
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
pub fn f_0045b0e3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45b0e3); }
 let mut pc: u32 = 0x45b0e3;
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
 0x45b0e3 => {
  { let v: u32 = 0x5c3564u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.zf { pc = 0x45b11a; continue; }
  pc = 0x45b0ec; continue;
 }
 0x45b0ec => {
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 2u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ebx); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 6u32); cpu.edx = v; }
  { let v: u32 = 0xb84u32.wrapping_add(cpu.esi).wrapping_add(cpu.edx.wrapping_mul(1)); cpu.eax = v; }
  cpu.push(0x45b102); f_0044effc(cpu);
  pc = 0x45b11a; continue;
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
pub fn f_0045b104(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45b104); }
 let mut pc: u32 = 0x45b104;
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
 0x45b104 => {
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 2u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ebx); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 6u32); cpu.edx = v; }
  { let v: u32 = 0xb84u32.wrapping_add(cpu.esi).wrapping_add(cpu.edx.wrapping_mul(1)); cpu.eax = v; }
  cpu.push(0x45b11a); f_0044f4d0(cpu);
  pc = 0x45b11a; continue;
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
pub fn f_0045b140(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45b140); }
 let mut pc: u32 = 0x45b140;
 loop { match pc {
 0x45b140 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x5c8180u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { cpu.sub32(cpu.eax, 0xeu32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x45b3e4; continue; }
  pc = 0x45b155; continue;
 }
 0x45b155 => {
  { let v: u32 = cpu.r32(0x47dee0u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.ecx = v; }
  cpu.poll(); pc = cpu.ecx; continue;
 }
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
pub fn f_0045b15e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45b15e); }
 let mut pc: u32 = 0x45b15e;
 loop { match pc {
 0x45b15e => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  cpu.push(0x45b165); f_0044f9e4(cpu);
  { let v: u32 = cpu.dec32(cpu.r32(0x5c8180u32)); cpu.w32(0x5c8180u32, v); }
  cpu.push(0x45b170); f_00444e3c(cpu);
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
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045b17b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45b17b); }
 let mut pc: u32 = 0x45b17b;
 loop { match pc {
 0x45b17b => {
  cpu.push(0x45b180); f_00444e3c(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  cpu.push(0x45b187); f_00423d0a(cpu);
  { let v: u32 = cpu.r32(0x5c8184u32); cpu.eax = v; }
  { let v: u32 = 0x5c3564u32; cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if !cpu.zf { pc = 0x45b1b8; continue; }
  pc = 0x45b195; continue;
 }
 0x45b195 => {
  cpu.push(0x45b19a); f_0044d70c(cpu);
  { let v: u32 = 0xc0u32; cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.edx = v; }
  cpu.push(0x45b1a9); f_0045c858(cpu);
  cpu.push(0x45b1ae); f_0045abb8(cpu);
  cpu.push(0x45b1b3); f_00455660(cpu);
  { let v: u32 = cpu.r32(0x5c8184u32); cpu.eax = v; }
  pc = 0x45b1b8; continue;
 }
 0x45b1b8 => {
  { let v: u32 = cpu.eax.wrapping_add(0x4184u32); cpu.eax = v; }
  cpu.push(0x45b1c3); f_0042e54c(cpu);
  { let v: u32 = cpu.r32(0x5c8184u32); cpu.eax = v; }
  { let v: u32 = 0x5c3564u32; cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if !cpu.zf { pc = 0x45b1e9; continue; }
  pc = 0x45b1d1; continue;
 }
 0x45b1d1 => {
  { let v: u32 = cpu.r32(0x5b9f08u32); cpu.ebx = v; }
  cpu.push(0x45b1dc); f_0043ff94(cpu);
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if !cpu.zf { pc = 0x45b40f; continue; }
  pc = 0x45b1e4; continue;
 }
 0x45b1e4 => {
  { let v: u32 = cpu.r32(0x5c8184u32); cpu.eax = v; }
  pc = 0x45b1e9; continue;
 }
 0x45b1e9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = 0xfffff27eu32; cpu.edx = v; }
  cpu.push(0x45b1f5); f_0045bd58(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  cpu.push(0x45b1fc); f_00423d0a(cpu);
  { cpu.sub32(cpu.r32(0x5c3560u32), 0x1u32); }
  if cpu.zf { pc = 0x45b211; continue; }
  pc = 0x45b205; continue;
 }
 0x45b205 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.push(0x45b20f); f_0044d7c0(cpu);
  pc = 0x45b222; continue;
 }
 0x45b211 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  cpu.push(0x45b218); f_0044d7c0(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x5c3560u32, v); }
  pc = 0x45b222; continue;
 }
 0x45b222 => {
  { let v: u32 = cpu.r32(0x5c8184u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  cpu.push(0x45b230); f_00460450(cpu);
  { let v: u32 = cpu.r32(0x5c8184u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4bd0u32); cpu.eax = v; }
  cpu.push(0x45b240); f_0045d828(cpu);
  { let v: u32 = cpu.r32(0x5c8184u32); cpu.ebx = v; }
  { let v: u32 = 0x220u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xb7cu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xb80u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  cpu.push(0x45b25c); f_00461294(cpu);
  { let v: u32 = cpu.r32(0x5c8184u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4998u32); cpu.eax = v; }
  cpu.push(0x45b26c); f_0045d648(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x45af94u32; cpu.edx = v; }
  { let v: u32 = 0x80d0u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x45b287); f_0045c310(cpu);
  { let v: u32 = cpu.r32(0x5c8184u32); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x8fcu32); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5c8174u32, v); }
  cpu.push(0x45b2a2); f_0044c31c(cpu);
  { let v: u32 = cpu.r32(0x5c8184u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x2bcu32); cpu.eax = v; }
  cpu.push(0x45b2b2); f_0044c294(cpu);
  { let v: u32 = cpu.r32(0x5c8184u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4ab0u32); cpu.eax = v; }
  cpu.push(0x45b2c2); f_0045e7f4(cpu);
  { let v: u32 = cpu.r32(0x5c8184u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x3cu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  cpu.push(0x45b2d7); f_0044c1d4(cpu);
  { let v: u32 = cpu.r32(0x5c8184u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4b94u32); cpu.eax = v; }
  cpu.push(0x45b2e7); f_00458f8c(cpu);
  { let v: u32 = 0x37u32; cpu.eax = v; }
  cpu.push(0x45b2f1); f_0045e708(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45b2fd); f_0045e708(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = 0x37u32; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x45b30b); f_0045e690(cpu);
  { let v: u32 = 0x2fu32; cpu.eax = v; }
  cpu.push(0x45b315); f_0045e708(cpu);
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  cpu.push(0x45b31c); f_00462c94(cpu);
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  cpu.push(0x45b328); f_0045e690(cpu);
  { let v: u32 = 0x1u32; cpu.eax = v; }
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
 0x45b40f => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5b9ef4u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x5c8180u32, v); }
  cpu.push(0x45b422); f_0045bb80(cpu);
  { let v: u32 = cpu.r32(0x5b9f08u32); cpu.eax = v; }
  cpu.push(0x45b42c); f_004402dc(cpu);
  { let v: u32 = cpu.r32(0x5b9f08u32); cpu.eax = v; }
  cpu.push(0x45b436); f_0045de60(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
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
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045b33d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45b33d); }
 let mut pc: u32 = 0x45b33d;
 loop { match pc {
 0x45b33d => {
  { let v: u32 = cpu.r32(0x5c8174u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45b3f9; continue; }
  pc = 0x45b34a; continue;
 }
 0x45b34a => {
  { let v: u32 = cpu.r32(0x5c8184u32); cpu.eax = v; }
  { let v: u32 = 0x5c3564u32; cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if !cpu.zf { pc = 0x45b36c; continue; }
  pc = 0x45b358; continue;
 }
 0x45b358 => {
  { let v: u32 = cpu.r32(0x5b9ef0u32); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x45b367); f_004364a4(cpu);
  { let v: u32 = cpu.r32(0x5c8184u32); cpu.eax = v; }
  pc = 0x45b36c; continue;
 }
 0x45b36c => {
  { let v: u32 = cpu.r32(0x4994u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x45b385; continue; }
  pc = 0x45b376; continue;
 }
 0x45b376 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.push(0x45b380); f_00445198(cpu);
  { let v: u32 = cpu.r32(0x5c8184u32); cpu.eax = v; }
  pc = 0x45b385; continue;
 }
 0x45b385 => {
  { let v: u32 = cpu.eax.wrapping_add(0x4988u32); cpu.eax = v; }
  cpu.push(0x45b390); f_00444a94(cpu);
  { let v: u32 = cpu.r32(0x5c8184u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4aacu32.wrapping_add(cpu.edx)); cpu.eax = v; }
  cpu.push(0x45b3a1); f_0045d548(cpu);
  { let v: u32 = cpu.r32(0x5c8184u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4984u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45b3b5; continue; }
  pc = 0x45b3b0; continue;
 }
 0x45b3b0 => {
  cpu.push(0x45b3b5); f_0044e1bc(cpu);
  pc = 0x45b3b5; continue;
 }
 0x45b3b5 => {
  cpu.push(0x45b3ba); f_0045b048(cpu);
  { let v: u32 = cpu.dec32(cpu.r32(0x5c8180u32)); cpu.w32(0x5c8180u32, v); }
  { let v: u32 = cpu.r32(0x5c8184u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4184u32); cpu.eax = v; }
  cpu.push(0x45b3d0); f_0042e54c(cpu);
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.push(0x45b3da); f_0042daa8(cpu);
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
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045b3e2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45b3e2); }
 let mut pc: u32 = 0x45b3e2;
 loop { match pc {
 0x45b3e2 => {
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
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045b460(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45b460); }
 let mut pc: u32 = 0x45b460;
 loop { match pc {
 0x45b460 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x5b9ef4u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x45b49d; continue; }
  pc = 0x45b46e; continue;
 }
 0x45b46e => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45b4d5; continue; }
  pc = 0x45b476; continue;
 }
 0x45b476 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x45b4b2; continue; }
  pc = 0x45b47b; continue;
 }
 0x45b47b => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x45b4a6; continue; }
  pc = 0x45b480; continue;
 }
 0x45b480 => {
  cpu.push(0x45b485); f_00441968(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45b493; continue; }
  pc = 0x45b489; continue;
 }
 0x45b489 => {
  { let v: u32 = 0xau32; cpu.eax = v; }
  cpu.push(0x45b493); f_0043d368(cpu);
  pc = 0x45b493; continue;
 }
 0x45b493 => {
  { let v: u32 = 0x4u32; cpu.w32(0x5b9ef4u32, v); }
  pc = 0x45b49d; continue;
 }
 0x45b49d => {
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45b4a6 => {
  { let v: u32 = 0x0u32; cpu.w32(0x5b9ef4u32, v); }
  cpu.poll(); pc = 0x45b49d; continue;
 }
 0x45b4b2 => {
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  { let v: u32 = 0x5c3564u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x5c8188u32, v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x45b4c9); f_0045af00(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x5b9ef4u32, v); }
  cpu.poll(); pc = 0x45b49d; continue;
 }
 0x45b4d5 => {
  cpu.push(0x45b4da); f_00441dbc(cpu);
  cpu.poll(); pc = 0x45b49d; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045b4dc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45b4dc); }
 let mut pc: u32 = 0x45b4dc;
 loop { match pc {
 0x45b4dc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x5c8178u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (cpu.sf == cpu.of) { pc = 0x45b55f; continue; }
  pc = 0x45b4ef; continue;
 }
 0x45b4ef => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45b528; continue; }
  pc = 0x45b4f3; continue;
 }
 0x45b4f3 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5c817cu32); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 2u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 6u32); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffb3f0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.ebx = v; }
  cpu.push(0x45b515); f_0045bd9c(cpu);
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if !cpu.zf { pc = 0x45b558; continue; }
  pc = 0x45b519; continue;
 }
 0x45b519 => {
  cpu.push(0x45b51e); f_0045c584(cpu);
  cpu.push(0x45b523); f_0045c3cc(cpu);
  { let v: u32 = cpu.r32(0x5c8178u32); cpu.eax = v; }
  pc = 0x45b528; continue;
 }
 0x45b528 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5c817cu32); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 2u32); cpu.edx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax); cpu.ebx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x5c8178u32, v); }
  { let v: u32 = cpu.shl32(cpu.edx, 6u32); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  cpu.push(0x45b54e); f_0045ae20(cpu);
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45b558 => {
  { let v: u32 = cpu.r32(0x5c8178u32); cpu.eax = v; }
  cpu.poll(); pc = 0x45b528; continue;
 }
 0x45b55f => {
  { let v: u32 = 0x47df35u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45b56e); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0x5c8178u32); cpu.eax = v; }
  cpu.poll(); pc = 0x45b4ef; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045b578(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45b578); }
 let mut pc: u32 = 0x45b578;
 loop { match pc {
 0x45b578 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x5c8180u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x45b5c2; continue; }
  pc = 0x45b589; continue;
 }
 0x45b589 => {
  { let v: u32 = cpu.r32(0x5c8178u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x45b5d8; continue; }
  pc = 0x45b593; continue;
 }
 0x45b593 => {
  { let v: u32 = 0xfffffffbu32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5c8178u32, v); }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x5c817cu32); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 6u32); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  cpu.push(0x45b5be); f_0045af00(cpu);
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x45b5cc; continue; }
  pc = 0x45b5c2; continue;
 }
 0x45b5c2 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45b5cc => {
  { let v: u32 = 0x1u32; cpu.w32(0x5c3560u32, v); }
  cpu.poll(); pc = 0x45b5c2; continue;
 }
 0x45b5d8 => {
  { let v: u32 = 0x47df55u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45b5e7); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0x5c8178u32); cpu.eax = v; }
  cpu.poll(); pc = 0x45b593; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045b5f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45b5f0); }
 let mut pc: u32 = 0x45b5f0;
 loop { match pc {
 0x45b5f0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = 0x5c3564u32; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  cpu.push(0x45b603); f_0045ae20(cpu);
  { let v: u32 = cpu.r32(0x5b9ef4u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45b654; continue; }
  pc = 0x45b60c; continue;
 }
 0x45b60c => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47df8au32; cpu.edx = v; }
  { let v = 0x291u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47df6fu32; cpu.push(v); }
  cpu.push(0x45b624); f_00442884(cpu);
  { let v: u32 = 0x47df8au32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x291u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47df9eu32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x45b642); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45b654); f_0043e9ec(cpu);
  pc = 0x45b654; continue;
 }
 0x45b654 => {
  { let v: u32 = 0x5c3564u32; cpu.eax = v; }
  { let v: u32 = 0x5c8178u32; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5b9f04u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x5b9f00u32, v); }
  { let v: u32 = cpu.r32(0x5c817cu32); cpu.eax = v; }
  { let v: u32 = 0x3u32; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5b9efcu32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x5b9ef4u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0x5b9f10u32, v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x5b9f0cu32, v); }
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
pub fn f_0045b698(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45b698); }
 let mut pc: u32 = 0x45b698;
 loop { match pc {
 0x45b698 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  cpu.push(0x45b6a4); f_00437084(cpu);
  { cpu.sub32(cpu.ebx, 0xffffffffu32); }
  if cpu.zf { pc = 0x45b73f; continue; }
  pc = 0x45b6ad; continue;
 }
 0x45b6ad => {
  { cpu.sub32(cpu.ebx, 0xfffffffeu32); }
  if !cpu.zf { pc = 0x45b6b8; continue; }
  pc = 0x45b6b2; continue;
 }
 0x45b6b2 => {
  { let v: u32 = cpu.r32(0x5b9ef8u32); cpu.ebx = v; }
  pc = 0x45b6b8; continue;
 }
 0x45b6b8 => {
  { cpu.sub32(cpu.ebx, 0x0u32); }
  if (cpu.sf == cpu.of) { pc = 0x45b705; continue; }
  pc = 0x45b6bd; continue;
 }
 0x45b6bd => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47df8au32; cpu.edx = v; }
  { let v = 0x2c1u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47df6fu32; cpu.push(v); }
  cpu.push(0x45b6d5); f_00442884(cpu);
  { let v: u32 = 0x47df8au32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x2c1u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47df9eu32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x45b6f3); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45b705); f_0043e9ec(cpu);
  pc = 0x45b705; continue;
 }
 0x45b705 => {
  { let v: u32 = 0x5c3564u32; cpu.eax = v; }
  { let v: u32 = 0x5c8178u32; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5b9f04u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x5b9f00u32, v); }
  { let v: u32 = cpu.r32(0x5c817cu32); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5b9efcu32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x5b9ef4u32, v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x5b9ef8u32, v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45b73f => {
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
pub fn f_0045b750(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45b750); }
 let mut pc: u32 = 0x45b750;
 loop { match pc {
 0x45b750 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x45b75a); f_0045c584(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x45b7a5; continue; }
  pc = 0x45b763; continue;
 }
 0x45b763 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47e1a3u32; cpu.edx = v; }
  { let v = 0x70u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47e188u32; cpu.push(v); }
  cpu.push(0x45b778); f_00442884(cpu);
  { let v: u32 = 0x47e1a3u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x70u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47e1b5u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x45b793); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45b7a5); f_0043e9ec(cpu);
  pc = 0x45b7a5; continue;
 }
 0x45b7a5 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff0u32); cpu.esp = v; }
  { let v: u32 = 0xffffffffu32; cpu.esi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = 0x5u32; cpu.eax = v; }
  cpu.push(0x45b7d2); f_004556b8(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  cpu.push(0x45b7d9); f_0045c584(cpu);
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x45b7e2); f_004588a0(cpu);
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x45b7eb); f_004579b8(cpu);
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if cpu.zf { pc = 0x45b7f8; continue; }
  pc = 0x45b7f3; continue;
 }
 0x45b7f3 => {
  { cpu.sub32(cpu.eax, 0x11u32); }
  if !cpu.zf { pc = 0x45b802; continue; }
  pc = 0x45b7f8; continue;
 }
 0x45b7f8 => {
  { let v: u32 = 0x0u32; cpu.w32(0x5c81acu32, v); }
  pc = 0x45b802; continue;
 }
 0x45b802 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x45b809); f_0045c3cc(cpu);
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
pub fn f_0045b814(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45b814); }
 let mut pc: u32 = 0x45b814;
 loop { match pc {
 0x45b814 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x2u32); }
  if cpu.zf { pc = 0x45b828; continue; }
  pc = 0x45b823; continue;
 }
 0x45b823 => {
  { cpu.sub32(cpu.ebx, 0x11u32); }
  if !cpu.zf { pc = 0x45b832; continue; }
  pc = 0x45b828; continue;
 }
 0x45b828 => {
  { let v: u32 = 0x1u32; cpu.w32(0x5c81acu32, v); }
  pc = 0x45b832; continue;
 }
 0x45b832 => {
  { let v: u32 = cpu.r32(0x5c81a8u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45b84c; continue; }
  pc = 0x45b83b; continue;
 }
 0x45b83b => {
  { cpu.sub32(cpu.ebx, 0x2u32); }
  if !cpu.zf { pc = 0x45b86c; continue; }
  pc = 0x45b840; continue;
 }
 0x45b840 => {
  { let v: u32 = 0x0u32; cpu.w32(0x5c81acu32, v); }
  pc = 0x45b86c; continue;
 }
 0x45b84c => {
  { let v: u32 = 0x3334000fu32; cpu.edx = v; }
  cpu.push(0x45b856); f_0045d950(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x45b876; continue; }
  pc = 0x45b85d; continue;
 }
 0x45b85d => {
  { cpu.sub32(cpu.ebx, 0x2u32); }
  if !cpu.zf { pc = 0x45b86c; continue; }
  pc = 0x45b862; continue;
 }
 0x45b862 => {
  { let v: u32 = 0x0u32; cpu.w32(0x5c81acu32, v); }
  pc = 0x45b86c; continue;
 }
 0x45b86c => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45b876 => {
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x45b750u32; cpu.edx = v; }
  { let v: u32 = 0x80b0u32; cpu.eax = v; }
  { let v: u32 = 0x8u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x45b89b); f_0045c310(cpu);
  cpu.poll(); pc = 0x45b86c; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045b8a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45b8a0); }
 let mut pc: u32 = 0x45b8a0;
 loop { match pc {
 0x45b8a0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  cpu.push(0x45b8ad); f_0045b814(cpu);
  { let v: u32 = 0x2fu32; cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.edx = v; }
  cpu.push(0x45b8bc); f_0045e690(cpu);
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
pub fn f_0045b8c8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45b8c8); }
 let mut pc: u32 = 0x45b8c8;
 loop { match pc {
 0x45b8c8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x5c81a8u32, v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x45b8e4); f_00440f70(cpu);
  { let v: u32 = cpu.r32(0x5c81a8u32); cpu.eax = v; }
  cpu.push(0x45b8ee); f_0044124c(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x33340019u32; cpu.edx = v; }
  cpu.push(0x45b8fa); f_0045d950(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x45bb64; continue; }
  pc = 0x45b904; continue;
 }
 0x45b904 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x200u32); }
  if (cpu.sf == cpu.of) { pc = 0x45bb48; continue; }
  pc = 0x45b912; continue;
 }
 0x45b912 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x3334001bu32; cpu.edx = v; }
  cpu.push(0x45b91e); f_0045d950(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x45bb2e; continue; }
  pc = 0x45b928; continue;
 }
 0x45b928 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  cpu.push(0x45b931); f_00441564(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x3334000fu32; cpu.edx = v; }
  cpu.push(0x45b93d); f_0045d950(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x45b98b; continue; }
  pc = 0x45b943; continue;
 }
 0x45b943 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47e1a3u32; cpu.edx = v; }
  { let v = 0xe1u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47e188u32; cpu.push(v); }
  cpu.push(0x45b95b); f_00442884(cpu);
  { let v: u32 = 0x47e1a3u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0xe1u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47e1b5u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x45b979); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45b98b); f_0043e9ec(cpu);
  pc = 0x45b98b; continue;
 }
 0x45b98b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x5c81a4u32, v); }
  { let v: u32 = 0x3334001cu32; cpu.edx = v; }
  cpu.push(0x45b9a0); f_0045d950(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x45bb14; continue; }
  pc = 0x45b9aa; continue;
 }
 0x45b9aa => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  cpu.push(0x45b9b5); f_00444fe0(cpu);
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xfffff27eu32); }
  if cpu.zf { pc = 0x45badb; continue; }
  pc = 0x45b9c4; continue;
 }
 0x45b9c4 => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  cpu.push(0x45b9d4); f_0045aad0(cpu);
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  cpu.push(0x45b9e1); f_0042dbec(cpu);
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  cpu.push(0x45b9f1); f_0045f118(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  cpu.push(0x45b9f9); f_00440f70(cpu);
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x45ba4c; continue; }
  pc = 0x45ba07; continue;
 }
 0x45ba07 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  pc = 0x45ba0a; continue;
 }
 0x45ba0a => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x45ba18; continue; }
  pc = 0x45ba0e; continue;
 }
 0x45ba0e => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x10u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.edx); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x45ba0a; continue; }
  pc = 0x45ba16; continue;
 }
 0x45ba16 => {
  pc = 0x45ba4c; continue;
 }
 0x45ba18 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x45ba4c; continue; }
  pc = 0x45ba1f; continue;
 }
 0x45ba1f => {
  { let v: u32 = 0x1u32; cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x8u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x45b750u32; cpu.edx = v; }
  { let v: u32 = 0x80b0u32; cpu.eax = v; }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x45ba49); f_0045c310(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.edx = v; }
  pc = 0x45ba4c; continue;
 }
 0x45ba4c => {
  { cpu.sub32(cpu.ebx, cpu.edx); }
  if cpu.zf { pc = 0x45bac7; continue; }
  pc = 0x45ba54; continue;
 }
 0x45ba54 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45ba9b; continue; }
  pc = 0x45ba5f; continue;
 }
 0x45ba5f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  cpu.push(0x45ba66); f_00453c68(cpu);
  { let v: u32 = 0x44u32.wrapping_add(cpu.edi); cpu.eax = v; }
  cpu.push(0x45ba6e); f_0045d828(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c81a0u32, v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c819cu32, v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8198u32, v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edi)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x5c8194u32, v); }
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
 0x45ba9b => {
  { let v: u32 = 0x1u32; cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x8u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x45b750u32; cpu.edx = v; }
  { let v: u32 = 0x80b0u32; cpu.eax = v; }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x45bac5); f_0045c310(cpu);
  cpu.poll(); pc = 0x45ba5f; continue;
 }
 0x45bac7 => {
  { let v: u32 = 0x47e24du32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x45bad6); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x45ba54; continue;
 }
 0x45badb => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  cpu.push(0x45bae8); f_0045aad0(cpu);
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  cpu.push(0x45baf8); f_0042dbec(cpu);
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  cpu.push(0x45bb05); f_0045f118(cpu);
  { let v: u32 = 0x12u32; cpu.eax = v; }
  cpu.push(0x45bb0f); f_0045b814(cpu);
  cpu.poll(); pc = 0x45ba5f; continue;
 }
 0x45bb14 => {
  { let v: u32 = 0x47e22du32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x45bb26); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  cpu.poll(); pc = 0x45b9aa; continue;
 }
 0x45bb2e => {
  { let v: u32 = 0x47e20cu32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x45bb40); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  cpu.poll(); pc = 0x45b928; continue;
 }
 0x45bb48 => {
  { let v: u32 = 0x47e1ecu32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x45bb5a); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.esi = v; }
  cpu.poll(); pc = 0x45b912; continue;
 }
 0x45bb64 => {
  { let v: u32 = 0x47e1ccu32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x45bb76); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  cpu.poll(); pc = 0x45b904; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045bb80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45bb80); }
 let mut pc: u32 = 0x45bb80;
 loop { match pc {
 0x45bb80 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x5c81acu32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45bc60; continue; }
  pc = 0x45bb90; continue;
 }
 0x45bb90 => {
  { let v: u32 = cpu.r32(0x5c81a8u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45bc4c; continue; }
  pc = 0x45bb9d; continue;
 }
 0x45bb9d => {
  cpu.push(0x45bba2); f_00437084(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x45bbab); f_004364a4(cpu);
  cpu.push(0x45bbb0); f_0042ccfc(cpu);
  cpu.push(0x45bbb5); f_0045d474(cpu);
  cpu.push(0x45bbba); f_0044d7d4(cpu);
  cpu.push(0x45bbbf); f_00453ec4(cpu);
  cpu.push(0x45bbc4); f_0044ed48(cpu);
  cpu.push(0x45bbc9); f_0044c350(cpu);
  cpu.push(0x45bbce); f_0045efb0(cpu);
  cpu.push(0x45bbd3); f_00464514(cpu);
  cpu.push(0x45bbd8); f_00455604(cpu);
  { let v: u32 = 0x32u32; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x45bbe4); f_0045e690(cpu);
  { let v: u32 = 0x34u32; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x45bbf0); f_0045e690(cpu);
  { let v: u32 = 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x45bbfc); f_0045e690(cpu);
  { let v: u32 = 0x20u32; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x45bc08); f_0045e690(cpu);
  { let v: u32 = 0x21u32; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x45bc14); f_0045e690(cpu);
  { let v: u32 = 0x22u32; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x45bc20); f_0045e690(cpu);
  cpu.push(0x45bc25); f_0044fab0(cpu);
  cpu.push(0x45bc2a); f_00458ec8(cpu);
  cpu.push(0x45bc2f); f_00444e3c(cpu);
  cpu.push(0x45bc34); f_00454ac0(cpu);
  { let v: u32 = 0x8000u32; cpu.eax = v; }
  { let v: u32 = 0x8000u32; cpu.edx = v; }
  cpu.push(0x45bc43); f_0045c858(cpu);
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45bc4c => {
  cpu.push(0x45bc51); f_00441320(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x5c81a8u32, v); }
  cpu.poll(); pc = 0x45bb9d; continue;
 }
 0x45bc60 => {
  { let v: u32 = 0x47e26du32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45bc6f); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x45bb90; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045bc74(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45bc74); }
 let mut pc: u32 = 0x45bc74;
 loop { match pc {
 0x45bc74 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0x47dfc0u32; cpu.eax = v; }
  cpu.push(0x45bc81); f_0044cac0(cpu);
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
pub fn f_0045bc8c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45bc8c); }
 let mut pc: u32 = 0x45bc8c;
 loop { match pc {
 0x45bc8c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0x33u32; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x45bc9b); f_0045e690(cpu);
  { let v: u32 = 0x23u32; cpu.eax = v; }
  cpu.push(0x45bca5); f_0045e708(cpu);
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = 0x24u32; cpu.eax = v; }
  cpu.push(0x45bcb1); f_0045e690(cpu);
  cpu.push(0x45bcb6); f_0044ee0c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x45d4c0u32; cpu.edx = v; }
  { let v: u32 = 0x8070u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x45bcd1); f_0045c310(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x44f40cu32; cpu.edx = v; }
  { let v: u32 = 0x8070u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x45bcec); f_0045c310(cpu);
  { let v: u32 = cpu.r32(0x5bb874u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45bd39; continue; }
  pc = 0x45bcf5; continue;
 }
 0x45bcf5 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x45ee70u32; cpu.edx = v; }
  { let v: u32 = 0x80a0u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x45bd10); f_0045c310(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x459dd0u32; cpu.edx = v; }
  { let v: u32 = 0x80a0u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x45bd2b); f_0045c310(cpu);
  cpu.push(0x45bd30); f_0045bc74(cpu);
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45bd39 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x442900u32; cpu.edx = v; }
  { let v: u32 = 0x8090u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x45bd54); f_0045c310(cpu);
  cpu.poll(); pc = 0x45bcf5; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045bd58(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45bd58); }
 let mut pc: u32 = 0x45bd58;
 loop { match pc {
 0x45bd58 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  cpu.push(0x45bd66); f_0045bb80(cpu);
  cpu.push(0x45bd6b); f_0043733c(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x45bd72); f_00440f70(cpu);
  cpu.push(0x45bd77); f_0045bc8c(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  cpu.push(0x45bd80); f_0045b8c8(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8190u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x5b9aa0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x5be720u32, v); }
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
pub fn f_0045bd9c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45bd9c); }
 let mut pc: u32 = 0x45bd9c;
 loop { match pc {
 0x45bd9c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x5c81a8u32); cpu.eax = v; }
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
pub fn f_0045bdb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45bdb0); }
 let mut pc: u32 = 0x45bdb0;
 loop { match pc {
 0x45bdb0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = 0x3334000fu32; cpu.edx = v; }
  cpu.push(0x45bdc4); f_0045d950(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45be09; continue; }
  pc = 0x45bdc8; continue;
 }
 0x45bdc8 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x45be09; continue; }
  pc = 0x45bdcf; continue;
 }
 0x45bdcf => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x8u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x45b750u32; cpu.edx = v; }
  { let v: u32 = 0x80b1u32; cpu.eax = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x45bdf6); f_0045c310(cpu);
  cpu.push(0x45bdfb); f_0045c584(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45be09; continue; }
  pc = 0x45bdff; continue;
 }
 0x45bdff => {
  cpu.push(0x45be04); f_0045c584(cpu);
  cpu.push(0x45be09); f_0045c664(cpu);
  pc = 0x45be09; continue;
 }
 0x45be09 => {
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
pub fn f_0045be14(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45be14); }
 let mut pc: u32 = 0x45be14;
 loop { match pc {
 0x45be14 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x20u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = 0x2fu32; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  cpu.push(0x45be2c); f_0045e708(cpu);
  { cpu.sub32(cpu.edi, cpu.eax); }
  if !cpu.zf { pc = 0x45be42; continue; }
  pc = 0x45be30; continue;
 }
 0x45be30 => {
  { let v: u32 = 0x37u32; cpu.eax = v; }
  cpu.push(0x45be3a); f_0045e708(cpu);
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if cpu.zf { pc = 0x45c084; continue; }
  pc = 0x45be42; continue;
 }
 0x45be42 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x47e2abu32; cpu.push(v); }
  cpu.push(0x45be51); f_00442884(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x37u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  cpu.push(0x45be60); f_0045e690(cpu);
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  { let v: u32 = 0x28u32; cpu.edx = v; }
  cpu.push(0x45be6f); f_0045e690(cpu);
  { let v: u32 = cpu.r32(0x5c8190u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45be84; continue; }
  pc = 0x45be78; continue;
 }
 0x45be78 => {
  { let v: u32 = 0x1u32; cpu.w32(0x5c8190u32, v); }
  pc = 0x45be89; continue;
 }
 0x45be84 => {
  cpu.push(0x45be89); f_0044b504(cpu);
  pc = 0x45be89; continue;
 }
 0x45be89 => {
  { let v: u32 = cpu.r32(0x5c819cu32); cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  cpu.push(0x45be95); f_00440f70(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x5c81a0u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x45bf84; continue; }
  pc = 0x45bea5; continue;
 }
 0x45bea5 => {
  { cpu.sub32(cpu.edi, cpu.r32(0x0u32.wrapping_add(cpu.ebx))); }
  if cpu.zf { pc = 0x45beb6; continue; }
  pc = 0x45bea9; continue;
 }
 0x45bea9 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x20u32); cpu.ebx = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x45bea5; continue; }
  pc = 0x45beb1; continue;
 }
 0x45beb1 => {
  pc = 0x45bf84; continue;
 }
 0x45beb6 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0x37u32; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5b9accu32, v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5b9ac8u32, v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5b9abcu32, v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5b9ac0u32, v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5b9ac4u32, v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5b9ad0u32, v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x45bf0e); f_0045e708(cpu);
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x37u32; cpu.eax = v; }
  cpu.push(0x45bf27); f_0045e708(cpu);
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x37u32; cpu.eax = v; }
  cpu.push(0x45bf42); f_0045e708(cpu);
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff0u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  cpu.push(0x45bf73); f_00406c44(cpu);
  { let v: u32 = 0x2fu32; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  cpu.push(0x45bf7f); f_0045e690(cpu);
  { let v: u32 = cpu.r32(0x5c81a0u32); cpu.eax = v; }
  pc = 0x45bf84; continue;
 }
 0x45bf84 => {
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.zf { pc = 0x45c078; continue; }
  pc = 0x45bf8c; continue;
 }
 0x45bf8c => {
  { let v: u32 = cpu.r32(0x5c8194u32); cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  cpu.push(0x45bf98); f_00440f70(cpu);
  { let v: u32 = cpu.r32(0x5c8198u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.edx, 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x45c031; continue; }
  pc = 0x45bfa9; continue;
 }
 0x45bfa9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  pc = 0x45bfab; continue;
 }
 0x45bfab => {
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.zf { pc = 0x45bfb9; continue; }
  pc = 0x45bfaf; continue;
 }
 0x45bfaf => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.edx); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x45bfab; continue; }
  pc = 0x45bfb4; continue;
 }
 0x45bfb4 => {
  pc = 0x45c031; continue;
 }
 0x45bfb9 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = 0x37u32; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x45bfc9); f_0045e708(cpu);
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x37u32; cpu.eax = v; }
  cpu.push(0x45bfe2); f_0045e708(cpu);
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.imul2_32(cpu.esi, cpu.edx); cpu.esi = v; }
  { let v: u32 = 0x37u32; cpu.eax = v; }
  cpu.push(0x45bffc); f_0045e708(cpu);
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff0u32); cpu.esp = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x2u32; cpu.edx = v; }
  cpu.push(0x45c02b); f_00406bc8(cpu);
  { let v: u32 = cpu.r32(0x5c8198u32); cpu.edx = v; }
  pc = 0x45c031; continue;
 }
 0x45c031 => {
  { cpu.sub32(cpu.ebx, cpu.edx); }
  if !cpu.zf { pc = 0x45c05b; continue; }
  pc = 0x45c035; continue;
 }
 0x45c035 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff0u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  cpu.push(0x45c05b); f_00406bc8(cpu);
  pc = 0x45c05b; continue;
 }
 0x45c05b => {
  cpu.push(0x45c060); f_00430540(cpu);
  cpu.push(0x45c065); f_0042b064(cpu);
  { let v: u32 = cpu.edi; cpu.eax = v; }
  cpu.push(0x45c06c); f_0042e230(cpu);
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
 0x45c078 => {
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
 0x45c084 => {
  { let v: u32 = 0x47e298u32; cpu.eax = v; }
  cpu.push(0x45c08e); f_00442810(cpu);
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
pub fn f_0045c0a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45c0a0); }
 let mut pc: u32 = 0x45c0a0;
 loop { match pc {
 0x45c0a0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5c8a18u32); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5c8a1cu32, v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45c0fb; continue; }
  pc = 0x45c0b8; continue;
 }
 0x45c0b8 => {
  { let v: u32 = 0x47e2c0u32; cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = 0x258c0u32; cpu.ecx = v; }
  cpu.push(0x45c0cc); f_00427ff8(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = 0x53535353u32; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x5c8a18u32, v); }
  { let v: u32 = 0x258c0u32; cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.stos(4, true); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x45c0ed; continue; }
  pc = 0x45c0eb; continue;
 }
 0x45c0eb => {
  { cpu.stos(1, true); }
  pc = 0x45c0ed; continue;
 }
 0x45c0ed => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c8a18u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45c171; continue; }
  pc = 0x45c0fb; continue;
 }
 0x45c0fb => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c81b8u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x5c81bcu32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x5c81c0u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x10bu32; cpu.ecx = v; }
  { let v: u32 = 0x858u32; cpu.ebx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x45c11d; continue;
 }
 0x45c11d => {
  { let v: u32 = cpu.r32(0x5c8a18u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffff7a8u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(8)), v); }
  { let v: u32 = cpu.r32(0x5c8a18u32); cpu.eax = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x858u32); cpu.ebx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffff7ccu32.wrapping_add(cpu.eax).wrapping_add(cpu.ecx.wrapping_mul(8)), v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x10bu32); cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, 0x258c0u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x45c11d; continue; }
  pc = 0x45c14d; continue;
 }
 0x45c14d => {
  { let v: u32 = cpu.r32(0x5c8a18u32); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x25068u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x5c8a18u32); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x2508cu32.wrapping_add(cpu.eax), v); }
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
 0x45c171 => {
  { let v: u32 = 0x47e2ccu32; cpu.edx = v; }
  { let v: u32 = 0x7u32; cpu.eax = v; }
  cpu.push(0x45c180); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0x5c8a18u32); cpu.eax = v; }
  cpu.poll(); pc = 0x45c0fb; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045c18c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45c18c); }
 let mut pc: u32 = 0x45c18c;
 loop { match pc {
 0x45c18c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0x5c81c4u32; cpu.eax = v; }
  cpu.push(0x45c199); f_0041abd8(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45c1a7; continue; }
  pc = 0x45c19d; continue;
 }
 0x45c19d => {
  { let v: u32 = cpu.r32(0x5c81c0u32); cpu.eax = v; }
  cpu.push(0x45c1a7); f_0045c4bc(cpu);
  pc = 0x45c1a7; continue;
 }
 0x45c1a7 => {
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
pub fn f_0045c1b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45c1b0); }
 let mut pc: u32 = 0x45c1b0;
 loop { match pc {
 0x45c1b0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c81c0u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c81b4u32, v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x45c1d4; continue; }
  pc = 0x45c1c7; continue;
 }
 0x45c1c7 => {
  { let v: u32 = cpu.r32(0x5c81b4u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c8a1cu32); cpu.edx = v; }
  pc = 0x45c1ff; continue;
 }
 0x45c1d4 => {
  { let v: u32 = cpu.r32(0x5c8a1cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5c81b4u32); cpu.eax = v; }
  pc = 0x45c1df; continue;
 }
 0x45c1df => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c81b4u32, v); }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x45c1f0; continue; }
  pc = 0x45c1e9; continue;
 }
 0x45c1e9 => {
  { let v: u32 = cpu.r32(0x5c81b4u32); cpu.eax = v; }
  pc = 0x45c1f9; continue;
 }
 0x45c1f0 => {
  { let v: u32 = cpu.r32(0x5c81b4u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (cpu.sf == cpu.of) { pc = 0x45c21b; continue; }
  pc = 0x45c1f9; continue;
 }
 0x45c1f9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { cpu.poll(); pc = 0x45c1df; continue; }
  pc = 0x45c1ff; continue;
 }
 0x45c1ff => {
  { cpu.sub32(cpu.eax, cpu.edx); }
  if cpu.zf { pc = 0x45c212; continue; }
  pc = 0x45c203; continue;
 }
 0x45c203 => {
  { let v: u32 = 0x47e2f3u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45c212); f_0043e9ec(cpu);
  pc = 0x45c212; continue;
 }
 0x45c212 => {
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45c21b => {
  { let v: u32 = 0x47e2d6u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x45c22d); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x5c8a1cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5c81b4u32); cpu.eax = v; }
  cpu.poll(); pc = 0x45c1f9; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045c240(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45c240); }
 let mut pc: u32 = 0x45c240;
 loop { match pc {
 0x45c240 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x5c81b0u32); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x45c255; continue; }
  pc = 0x45c251; continue;
 }
 0x45c251 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  let t = cpu.ebx; cpu.push(0x45c255); cpu.call(t);
  pc = 0x45c255; continue;
 }
 0x45c255 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45c2b0; continue; }
  pc = 0x45c260; continue;
 }
 0x45c260 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x5c81c0u32); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x45c2a5; continue; }
  pc = 0x45c26f; continue;
 }
 0x45c26f => {
  { cpu.sub32(cpu.r32(0x24u32.wrapping_add(cpu.ebx)), 0x4u32); }
  if !cpu.zf { pc = 0x45c29f; continue; }
  pc = 0x45c275; continue;
 }
 0x45c275 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x30u32.wrapping_add(cpu.ebx))); }
  if !cpu.zf { pc = 0x45c29f; continue; }
  pc = 0x45c27a; continue;
 }
 0x45c27a => {
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x5c81bcu32); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.zf { pc = 0x45c292; continue; }
  pc = 0x45c28b; continue;
 }
 0x45c28b => {
  { let v: u32 = 0x2u32; cpu.eax = v; }
  pc = 0x45c297; continue;
 }
 0x45c292 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x45c297; continue;
 }
 0x45c297 => {
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x45c29f); f_0045c1b0(cpu);
  pc = 0x45c29f; continue;
 }
 0x45c29f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { cpu.poll(); pc = 0x45c26f; continue; }
  pc = 0x45c2a5; continue;
 }
 0x45c2a5 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45c2b0 => {
  { let v: u32 = 0x47e310u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45c2bf); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x45c260; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045c2c4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45c2c4); }
 let mut pc: u32 = 0x45c2c4;
 loop { match pc {
 0x45c2c4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x5c81c0u32); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x45c2f8; continue; }
  pc = 0x45c2d7; continue;
 }
 0x45c2d7 => {
  { let v: u32 = 0x2u32; cpu.edi = v; }
  pc = 0x45c2dc; continue;
 }
 0x45c2dc => {
  { cpu.sub32(cpu.r32(0x24u32.wrapping_add(cpu.ebx)), 0x4u32); }
  if !cpu.zf { pc = 0x45c2f2; continue; }
  pc = 0x45c2e2; continue;
 }
 0x45c2e2 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x30u32.wrapping_add(cpu.ebx))); }
  if !cpu.zf { pc = 0x45c2f2; continue; }
  pc = 0x45c2e7; continue;
 }
 0x45c2e7 => {
  { let v: u32 = cpu.edi; cpu.w32(0x24u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x28u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x45c2f2); f_0045c1b0(cpu);
  pc = 0x45c2f2; continue;
 }
 0x45c2f2 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { cpu.poll(); pc = 0x45c2dc; continue; }
  pc = 0x45c2f8; continue;
 }
 0x45c2f8 => {
  cpu.push(0x45c2fd); f_0045c1b0(cpu);
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x45c304); f_0045c3cc(cpu);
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
pub fn f_0045c310(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45c310); }
 let mut pc: u32 = 0x45c310;
 loop { match pc {
 0x45c310 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x5c81b8u32); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  if cpu.zf { pc = 0x45c3b7; continue; }
  pc = 0x45c32f; continue;
 }
 0x45c32f => {
  { let v: u32 = cpu.r32(0x5c8a1cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5bb89cu32); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8a1cu32, v); }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x45c34e; continue; }
  pc = 0x45c344; continue;
 }
 0x45c344 => {
  { let v: u32 = cpu.r32(0x5c8a1cu32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5bb89cu32, v); }
  pc = 0x45c34e; continue;
 }
 0x45c34e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5c81bcu32); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5c81b8u32, v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45c3a9; continue; }
  pc = 0x45c363; continue;
 }
 0x45c363 => {
  { let v: u32 = cpu.r32(0x5c81c0u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x5c81c0u32, v); }
  pc = 0x45c370; continue;
 }
 0x45c370 => {
  { let v: u8 = 0x77u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x58u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x45c37d); f_0041abd8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x45c396); f_0043fdb4(cpu);
  cpu.push(0x45c39b); f_0045c1b0(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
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
 0x45c3a9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x5c81bcu32); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  cpu.poll(); pc = 0x45c370; continue;
 }
 0x45c3b7 => {
  { let v: u32 = 0x47e324u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45c3c6); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x45c32f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045c3cc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45c3cc); }
 let mut pc: u32 = 0x45c3cc;
 loop { match pc {
 0x45c3cc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x5c8a18u32); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.cf { pc = 0x45c4a8; continue; }
  pc = 0x45c3e2; continue;
 }
 0x45c3e2 => {
  { let v: u32 = cpu.eax.wrapping_add(0x25068u32); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (!cpu.cf && !cpu.zf) { pc = 0x45c4a8; continue; }
  pc = 0x45c3f0; continue;
 }
 0x45c3f0 => {
  cpu.push(0x45c3f5); f_0045c1b0(cpu);
  { let v: u32 = cpu.r32(0x5c8a1cu32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8a1cu32, v); }
  if (cpu.sf != cpu.of) { pc = 0x45c494; continue; }
  pc = 0x45c406; continue;
 }
 0x45c406 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x45c40d); f_0045c80c(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45c483; continue; }
  pc = 0x45c415; continue;
 }
 0x45c415 => {
  { let v: u32 = cpu.r32(0x5c81c0u32); cpu.ebx = v; }
  { let v: u32 = 0x5c81c0u32; cpu.edi = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x45c430; continue; }
  pc = 0x45c424; continue;
 }
 0x45c424 => {
  { cpu.sub32(cpu.ebx, cpu.esi); }
  if cpu.zf { pc = 0x45c44b; continue; }
  pc = 0x45c428; continue;
 }
 0x45c428 => {
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { cpu.poll(); pc = 0x45c424; continue; }
  pc = 0x45c430; continue;
 }
 0x45c430 => {
  { let v: u32 = 0x47e377u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x45c43f); f_0043e9ec(cpu);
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
 0x45c44b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.push(0x45c456); f_0045c240(cpu);
  { let v: u32 = cpu.r32(0x5c81b8u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x5c81b8u32, v); }
  cpu.push(0x45c468); f_0045c1b0(cpu);
  { cpu.sub32(cpu.ebx, cpu.r32(0x5c81bcu32)); }
  if !cpu.zf { pc = 0x45c477; continue; }
  pc = 0x45c470; continue;
 }
 0x45c470 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  cpu.push(0x45c477); f_0045c4bc(cpu);
  pc = 0x45c477; continue;
 }
 0x45c477 => {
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
 0x45c483 => {
  { let v: u32 = 0x47e361u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45c492); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x45c415; continue;
 }
 0x45c494 => {
  { let v: u32 = 0x47e34bu32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45c4a3); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x45c406; continue;
 }
 0x45c4a8 => {
  { let v: u32 = 0x47e335u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45c4b7); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x45c3f0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn o_0045c4bc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45c4bc); }
 let mut pc: u32 = 0x45c4bc;
 loop { match pc {
 0x45c4bc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x45c53c; continue; }
  pc = 0x45c4cb; continue;
 }
 0x45c4cb => {
  { let v: u32 = cpu.r32(0x5c8a18u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if cpu.cf { pc = 0x45c56f; continue; }
  pc = 0x45c4d8; continue;
 }
 0x45c4d8 => {
  { let v: u32 = cpu.eax.wrapping_add(0x25068u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (!cpu.cf && !cpu.zf) { pc = 0x45c56f; continue; }
  pc = 0x45c4e6; continue;
 }
 0x45c4e6 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x45c4ed); f_0045c80c(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45c55e; continue; }
  pc = 0x45c4f5; continue;
 }
 0x45c4f5 => {
  { let v: u32 = 0x1u32; cpu.esi = v; }
  pc = 0x45c4fa; continue;
 }
 0x45c4fa => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x3u32); }
  if !cpu.zf { pc = 0x45c51b; continue; }
  pc = 0x45c502; continue;
 }
 0x45c502 => {
  { let v: u32 = cpu.r32(0x2cu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x2cu32.wrapping_add(cpu.ebx), v); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x45c51b; continue; }
  pc = 0x45c50b; continue;
 }
 0x45c50b => {
  { let v: u32 = 0x2u32; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  pc = 0x45c51b; continue;
 }
 0x45c51b => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x45c536; continue; }
  pc = 0x45c520; continue;
 }
 0x45c520 => {
  { let v: u32 = cpu.esi; cpu.w32(0x24u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x5c81bcu32, v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x45c536); f_0041abf5(cpu);
  pc = 0x45c536; continue;
 }
 0x45c536 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { cpu.poll(); pc = 0x45c4fa; continue; }
  pc = 0x45c53c; continue;
 }
 0x45c53c => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x5c81c4u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x5c81bcu32, v); }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x45c553); f_0041abf5(cpu);
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45c55e => {
  { let v: u32 = 0x47e3b6u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45c56d); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x45c4f5; continue;
 }
 0x45c56f => {
  { let v: u32 = 0x47e39cu32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45c57e); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x45c4e6; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045c584(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45c584); }
 let mut pc: u32 = 0x45c584;
 loop { match pc {
 0x45c584 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x5c81bcu32); cpu.eax = v; }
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
pub fn f_0045c598(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45c598); }
 let mut pc: u32 = 0x45c598;
 loop { match pc {
 0x45c598 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x5c8a18u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  if cpu.cf { pc = 0x45c64a; continue; }
  pc = 0x45c5ae; continue;
 }
 0x45c5ae => {
  { let v: u32 = 0x25068u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.ebx, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x45c64a; continue; }
  pc = 0x45c5bc; continue;
 }
 0x45c5bc => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if cpu.cf { pc = 0x45c639; continue; }
  pc = 0x45c5c4; continue;
 }
 0x45c5c4 => {
  { let v: u32 = cpu.eax.wrapping_add(0x25068u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (!cpu.cf && !cpu.zf) { pc = 0x45c639; continue; }
  pc = 0x45c5d2; continue;
 }
 0x45c5d2 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x45c5d9); f_0045c80c(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45c628; continue; }
  pc = 0x45c5e1; continue;
 }
 0x45c5e1 => {
  { let v: u32 = cpu.esi; cpu.w32(0x2cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x45c617; continue; }
  pc = 0x45c5ec; continue;
 }
 0x45c5ec => {
  { let v: u32 = 0x3u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x45c5f9); f_0045c1b0(cpu);
  { let v: u32 = 0x4u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  cpu.push(0x45c601); f_0041abd8(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45c60c; continue; }
  pc = 0x45c605; continue;
 }
 0x45c605 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x45c60c); f_0045c4bc(cpu);
  pc = 0x45c60c; continue;
 }
 0x45c60c => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45c617 => {
  { let v: u32 = 0x47e41du32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45c626); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x45c5ec; continue;
 }
 0x45c628 => {
  { let v: u32 = 0x47e406u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45c637); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x45c5e1; continue;
 }
 0x45c639 => {
  { let v: u32 = 0x47e3efu32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45c648); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x45c5d2; continue;
 }
 0x45c64a => {
  { let v: u32 = 0x47e3d0u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x45c659); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0x5c8a18u32); cpu.eax = v; }
  cpu.poll(); pc = 0x45c5bc; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045c664(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45c664); }
 let mut pc: u32 = 0x45c664;
 loop { match pc {
 0x45c664 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x5c8a18u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if cpu.cf { pc = 0x45c79e; continue; }
  pc = 0x45c678; continue;
 }
 0x45c678 => {
  { let v: u32 = 0x25068u32.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.ebx, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x45c79e; continue; }
  pc = 0x45c686; continue;
 }
 0x45c686 => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if cpu.cf { pc = 0x45c78a; continue; }
  pc = 0x45c68e; continue;
 }
 0x45c68e => {
  { let v: u32 = cpu.eax.wrapping_add(0x25068u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (!cpu.cf && !cpu.zf) { pc = 0x45c78a; continue; }
  pc = 0x45c69c; continue;
 }
 0x45c69c => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x45c6a3); f_0045c80c(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45c776; continue; }
  pc = 0x45c6ab; continue;
 }
 0x45c6ab => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x45c6da; continue; }
  pc = 0x45c6b1; continue;
 }
 0x45c6b1 => {
  { let v: u32 = cpu.r32(0x5c81c0u32); cpu.eax = v; }
  { let v: u32 = 0x5c81c0u32; cpu.edx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45c6cb; continue; }
  pc = 0x45c6bf; continue;
 }
 0x45c6bf => {
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x45c6e5; continue; }
  pc = 0x45c6c3; continue;
 }
 0x45c6c3 => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x45c6bf; continue; }
  pc = 0x45c6cb; continue;
 }
 0x45c6cb => {
  { let v: u32 = 0x47e4bau32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x45c6da); f_0043e9ec(cpu);
  pc = 0x45c6da; continue;
 }
 0x45c6da => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45c6e5 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x45c6f5; continue; }
  pc = 0x45c6ed; continue;
 }
 0x45c6ed => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x45c6ed; continue; }
  pc = 0x45c6f5; continue;
 }
 0x45c6f5 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x45c702); f_0045c1b0(cpu);
  cpu.push(0x45c707); f_0045c584(cpu);
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if cpu.zf { pc = 0x45c724; continue; }
  pc = 0x45c70b; continue;
 }
 0x45c70b => {
  { cpu.sub32(cpu.r32(0x24u32.wrapping_add(cpu.ebx)), 0x2u32); }
  if !cpu.zf { pc = 0x45c765; continue; }
  pc = 0x45c715; continue;
 }
 0x45c715 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x45c749; continue; }
  pc = 0x45c71d; continue;
 }
 0x45c71d => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x45c754; continue; }
  pc = 0x45c722; continue;
 }
 0x45c722 => {
  pc = 0x45c749; continue;
 }
 0x45c724 => {
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x2cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebx.wrapping_add(0x4u32); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x45c73e); f_0041abd8(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45c749; continue; }
  pc = 0x45c742; continue;
 }
 0x45c742 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x45c749); f_0045c4bc(cpu);
  pc = 0x45c749; continue;
 }
 0x45c749 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45c754 => {
  { let v: u32 = 0x47e4a1u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45c763); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x45c749; continue;
 }
 0x45c765 => {
  { let v: u32 = 0x47e488u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45c774); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x45c715; continue;
 }
 0x45c776 => {
  { let v: u32 = 0x47e46fu32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45c785); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x45c6ab; continue;
 }
 0x45c78a => {
  { let v: u32 = 0x47e456u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45c799); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x45c69c; continue;
 }
 0x45c79e => {
  { let v: u32 = 0x47e431u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x45c7ad); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0x5c8a18u32); cpu.eax = v; }
  cpu.poll(); pc = 0x45c686; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045c7b8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45c7b8); }
 let mut pc: u32 = 0x45c7b8;
 loop { match pc {
 0x45c7b8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x5c8a18u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if cpu.cf { pc = 0x45c7fb; continue; }
  pc = 0x45c7c8; continue;
 }
 0x45c7c8 => {
  { let v: u32 = cpu.eax.wrapping_add(0x25068u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (!cpu.cf && !cpu.zf) { pc = 0x45c7fb; continue; }
  pc = 0x45c7d2; continue;
 }
 0x45c7d2 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x45c7d9); f_0045c80c(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45c7ea; continue; }
  pc = 0x45c7dd; continue;
 }
 0x45c7dd => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45c7ea => {
  { let v: u32 = 0x47e4fau32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45c7f9); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x45c7dd; continue;
 }
 0x45c7fb => {
  { let v: u32 = 0x47e4e2u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45c80a); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x45c7d2; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045c80c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45c80c); }
 let mut pc: u32 = 0x45c80c;
 loop { match pc {
 0x45c80c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x5c8a18u32); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if cpu.cf { pc = 0x45c841; continue; }
  pc = 0x45c81d; continue;
 }
 0x45c81d => {
  { let v: u32 = cpu.eax.wrapping_add(0x25068u32); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (!cpu.cf && !cpu.zf) { pc = 0x45c841; continue; }
  pc = 0x45c827; continue;
 }
 0x45c827 => {
  { cpu.sub8(cpu.r8(0x58u32.wrapping_add(cpu.ecx)), 0x77u8); }
  if !cpu.zf { pc = 0x45c83d; continue; }
  pc = 0x45c82d; continue;
 }
 0x45c82d => {
  { let v: u32 = 0x1u32; cpu.edx = v; }
  pc = 0x45c832; continue;
 }
 0x45c832 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45c83d => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.poll(); pc = 0x45c832; continue;
 }
 0x45c841 => {
  { let v: u32 = 0x47e512u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x45c853); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  cpu.poll(); pc = 0x45c827; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045c858(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45c858); }
 let mut pc: u32 = 0x45c858;
 loop { match pc {
 0x45c858 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x5c81c0u32); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = 0x5c81c0u32; cpu.esi = v; }
  if cpu.zf { pc = 0x45c8bc; continue; }
  pc = 0x45c87f; continue;
 }
 0x45c87f => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax & cpu.edi; cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if !cpu.zf { pc = 0x45c8b4; continue; }
  pc = 0x45c88b; continue;
 }
 0x45c88b => {
  { cpu.sub32(cpu.ebx, cpu.r32(0x5c81bcu32)); }
  if cpu.zf { pc = 0x45c8b4; continue; }
  pc = 0x45c893; continue;
 }
 0x45c893 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x45c8a1); f_0045c240(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x5c81b8u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x5c81b8u32, v); }
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  pc = 0x45c8b4; continue;
 }
 0x45c8b4 => {
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { cpu.poll(); pc = 0x45c87f; continue; }
  pc = 0x45c8bc; continue;
 }
 0x45c8bc => {
  { let v: u32 = cpu.r32(0x5c8a1cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8a1cu32, v); }
  if (cpu.sf != cpu.of) { pc = 0x45c8e1; continue; }
  pc = 0x45c8cd; continue;
 }
 0x45c8cd => {
  cpu.push(0x45c8d2); f_0045c1b0(cpu);
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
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
 0x45c8e1 => {
  { let v: u32 = 0x47e52cu32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45c8f0); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x45c8cd; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045c8f4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45c8f4); }
 let mut pc: u32 = 0x45c8f4;
 loop { match pc {
 0x45c8f4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x45c9e8; continue; }
  pc = 0x45c905; continue;
 }
 0x45c905 => {
  { let v: u32 = cpu.r32(0x5c81bcu32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45c9cf; continue; }
  pc = 0x45c912; continue;
 }
 0x45c912 => {
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.zf { pc = 0x45c9b6; continue; }
  pc = 0x45c91a; continue;
 }
 0x45c91a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x45c93a; continue; }
  pc = 0x45c922; continue;
 }
 0x45c922 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  pc = 0x45c926; continue;
 }
 0x45c926 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if cpu.zf { pc = 0x45c98d; continue; }
  pc = 0x45c930; continue;
 }
 0x45c930 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { cpu.poll(); pc = 0x45c926; continue; }
  pc = 0x45c936; continue;
 }
 0x45c936 => {
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x45c93a; continue;
 }
 0x45c93a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45c9a5; continue; }
  pc = 0x45c944; continue;
 }
 0x45c944 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45c999; continue; }
  pc = 0x45c94e; continue;
 }
 0x45c94e => {
  { let v: u32 = cpu.r32(0x5c81bcu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x5c81c0u32); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  { let v: u32 = 0x5c81c0u32; cpu.ebx = v; }
  if cpu.zf { pc = 0x45c981; continue; }
  pc = 0x45c963; continue;
 }
 0x45c963 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x45c965; continue;
 }
 0x45c965 => {
  { cpu.sub32(cpu.edx, cpu.eax); }
  if cpu.zf { pc = 0x45c973; continue; }
  pc = 0x45c969; continue;
 }
 0x45c969 => {
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  if !cpu.zf { cpu.poll(); pc = 0x45c965; continue; }
  pc = 0x45c971; continue;
 }
 0x45c971 => {
  pc = 0x45c981; continue;
 }
 0x45c973 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x45c981; continue;
 }
 0x45c981 => {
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
 0x45c98d => {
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
 0x45c999 => {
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
 0x45c9a5 => {
  { let v: u32 = 0x47e59cu32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45c9b4); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x45c944; continue;
 }
 0x45c9b6 => {
  { let v: u32 = 0x47e580u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45c9c5); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0x5c81bcu32); cpu.eax = v; }
  cpu.poll(); pc = 0x45c91a; continue;
 }
 0x45c9cf => {
  { let v: u32 = 0x47e564u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45c9de); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0x5c81bcu32); cpu.eax = v; }
  cpu.poll(); pc = 0x45c912; continue;
 }
 0x45c9e8 => {
  { let v: u32 = 0x47e548u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45c9f7); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x45c905; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045c9fc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45c9fc); }
 let mut pc: u32 = 0x45c9fc;
 loop { match pc {
 0x45c9fc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x5c81bcu32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45ca4e; continue; }
  pc = 0x45ca0c; continue;
 }
 0x45ca0c => {
  { let v: u32 = cpu.r32(0x5c81c0u32); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x45ca45; continue; }
  pc = 0x45ca16; continue;
 }
 0x45ca16 => {
  { let v: u32 = cpu.r32(0x5c81bcu32); cpu.ecx = v; }
  pc = 0x45ca1c; continue;
 }
 0x45ca1c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.zf { pc = 0x45ca2a; continue; }
  pc = 0x45ca22; continue;
 }
 0x45ca22 => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x45ca1c; continue; }
  pc = 0x45ca28; continue;
 }
 0x45ca28 => {
  pc = 0x45ca45; continue;
 }
 0x45ca2a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x5c81bcu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c81c0u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x5c81bcu32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c81c0u32, v); }
  pc = 0x45ca45; continue;
 }
 0x45ca45 => {
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45ca4e => {
  { let v: u32 = 0x47e5b8u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45ca5d); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x45ca0c; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045ca60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45ca60); }
 let mut pc: u32 = 0x45ca60;
 loop { match pc {
 0x45ca60 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c81b0u32, v); }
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
pub fn f_0045ca80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45ca80); }
 let mut pc: u32 = 0x45ca80;
 loop { match pc {
 0x45ca80 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8b94u32, v); }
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
pub fn f_0045ca94(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45ca94); }
 let mut pc: u32 = 0x45ca94;
 loop { match pc {
 0x45ca94 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8b94u32, v); }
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
pub fn f_0045caac(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45caac); }
 let mut pc: u32 = 0x45caac;
 loop { match pc {
 0x45caac => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.esi); }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  if cpu.zf { pc = 0x45cb60; continue; }
  pc = 0x45caca; continue;
 }
 0x45caca => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if !cpu.zf { pc = 0x45cbed; continue; }
  pc = 0x45cad5; continue;
 }
 0x45cad5 => {
  { cpu.sub32(cpu.r32(0x5c8b70u32), 0xau32); }
  if cpu.cf { pc = 0x45cb20; continue; }
  pc = 0x45cade; continue;
 }
 0x45cade => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47e66bu32; cpu.edx = v; }
  { let v = 0x6du32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47e650u32; cpu.push(v); }
  cpu.push(0x45caf3); f_00442884(cpu);
  { let v: u32 = 0x47e66bu32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x6du32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47e67eu32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x45cb0e); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45cb20); f_0043e9ec(cpu);
  pc = 0x45cb20; continue;
 }
 0x45cb20 => {
  { let v: u32 = cpu.r32(0x5c8b70u32); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = 0x5c8a80u32.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x5c8b70u32); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = 0x5c8a80u32.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x5c8a84u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x5c8b70u32)); cpu.w32(0x5c8b70u32, v); }
  pc = 0x45cbed; continue;
 }
 0x45cb60 => {
  { cpu.sub32(cpu.r32(0x5c8b74u32), 0xau32); }
  if cpu.cf { pc = 0x45cbab; continue; }
  pc = 0x45cb69; continue;
 }
 0x45cb69 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47e66bu32; cpu.edx = v; }
  { let v = 0x63u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47e650u32; cpu.push(v); }
  cpu.push(0x45cb7e); f_00442884(cpu);
  { let v: u32 = 0x47e66bu32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x63u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47e67eu32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x45cb99); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45cbab); f_0043e9ec(cpu);
  pc = 0x45cbab; continue;
 }
 0x45cbab => {
  { let v: u32 = cpu.r32(0x5c8b74u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = 0x5c8a80u32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x5c8af8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x7cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x5c8b74u32); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax.wrapping_mul(8)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = 0x5c8a80u32.wrapping_add(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x80u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x5c8b74u32)); cpu.w32(0x5c8b74u32, v); }
  pc = 0x45cbed; continue;
 }
 0x45cbed => {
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
pub fn f_0045cbfc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45cbfc); }
 let mut pc: u32 = 0x45cbfc;
 loop { match pc {
 0x45cbfc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x45cc18); f_0044cc10(cpu);
  { let v: u32 = 0xffffffbcu32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x11u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x45cf68; continue; }
  pc = 0x45cc24; continue;
 }
 0x45cc24 => {
  { let v: u32 = cpu.r32(0x47e4d8u32.wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.ebx = v; }
  cpu.poll(); pc = cpu.ebx; continue;
 }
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
pub fn f_0045cc2d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45cc2d); }
 let mut pc: u32 = 0x45cc2d;
 loop { match pc {
 0x45cc2d => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = 0x27fu32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x1afu32); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x5c8b70u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x0u32); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  if (cpu.cf || cpu.zf) { pc = 0x45ccc5; continue; }
  pc = 0x45cc54; continue;
 }
 0x45cc54 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edi = v; }
  pc = 0x45cc62; continue;
 }
 0x45cc62 => {
  { let v: u32 = cpu.r32(0x5c8a80u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = 0x5c8a80u32.wrapping_add(cpu.eax); cpu.ebx = v; }
  { let v: u32 = 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xcu32); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x45ccc1; continue; }
  pc = 0x45cc80; continue;
 }
 0x45cc80 => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x45ccc1; continue; }
  pc = 0x45cc89; continue;
 }
 0x45cc89 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x5c8a78u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x45cca1; continue; }
  pc = 0x45cc96; continue;
 }
 0x45cc96 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x45ccf2; continue; }
  pc = 0x45cca1; continue;
 }
 0x45cca1 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), cpu.ecx); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  if (cpu.sf != cpu.of) { pc = 0x45ccb3; continue; }
  pc = 0x45ccac; continue;
 }
 0x45ccac => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x45ccf2; continue; }
  pc = 0x45ccb3; continue;
 }
 0x45ccb3 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  if (cpu.sf == cpu.of) { pc = 0x45ccc1; continue; }
  pc = 0x45ccba; continue;
 }
 0x45ccba => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x45ccf2; continue; }
  pc = 0x45ccc1; continue;
 }
 0x45ccc1 => {
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.cf { cpu.poll(); pc = 0x45cc62; continue; }
  pc = 0x45ccc5; continue;
 }
 0x45ccc5 => {
  { let v: u32 = cpu.r32(0x5c8a78u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x0u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x45cf68; continue; }
  pc = 0x45ccd3; continue;
 }
 0x45ccd3 => {
  { let v: u32 = cpu.r32(0x5c8b8cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5c8b90u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x47e5e0u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x5c8a78u32, v); }
  pc = 0x45cf68; continue;
 }
 0x45ccf2 => {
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
pub fn f_0045ccfe(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45ccfe); }
 let mut pc: u32 = 0x45ccfe;
 loop { match pc {
 0x45ccfe => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5c8b74u32); cpu.eax = v; }
  { let v: u32 = 0x1afu32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, 0x0u32); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  if (cpu.cf || cpu.zf) { pc = 0x45cd96; continue; }
  pc = 0x45cd1c; continue;
 }
 0x45cd1c => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edi = v; }
  pc = 0x45cd2d; continue;
 }
 0x45cd2d => {
  { let v: u32 = cpu.r32(0x5c8af8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = 0x5c8a80u32.wrapping_add(cpu.eax); cpu.ebx = v; }
  { let v: u32 = 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xcu32); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x45cd92; continue; }
  pc = 0x45cd4b; continue;
 }
 0x45cd4b => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x45cd92; continue; }
  pc = 0x45cd54; continue;
 }
 0x45cd54 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x5c8af0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x45cd6c; continue; }
  pc = 0x45cd61; continue;
 }
 0x45cd61 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x45cdc2; continue; }
  pc = 0x45cd6c; continue;
 }
 0x45cd6c => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x80u32.wrapping_add(cpu.ebx)), cpu.ecx); }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  if (cpu.sf != cpu.of) { pc = 0x45cd84; continue; }
  pc = 0x45cd7d; continue;
 }
 0x45cd7d => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x45cdc2; continue; }
  pc = 0x45cd84; continue;
 }
 0x45cd84 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  if (cpu.sf == cpu.of) { pc = 0x45cd92; continue; }
  pc = 0x45cd8b; continue;
 }
 0x45cd8b => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x45cdc2; continue; }
  pc = 0x45cd92; continue;
 }
 0x45cd92 => {
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.cf { cpu.poll(); pc = 0x45cd2d; continue; }
  pc = 0x45cd96; continue;
 }
 0x45cd96 => {
  { let v: u32 = cpu.r32(0x5c8a7cu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x0u32); }
  if (cpu.sf != cpu.of) { pc = 0x45cf68; continue; }
  pc = 0x45cda4; continue;
 }
 0x45cda4 => {
  { let v: u32 = cpu.r32(0x5c8b7cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5c8b80u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x47e5e4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8a7cu32, v); }
  pc = 0x45cf68; continue;
 }
 0x45cdc2 => {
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
pub fn f_0045cdce(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45cdce); }
 let mut pc: u32 = 0x45cdce;
 loop { match pc {
 0x45cdce => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = 0x1afu32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x27fu32); cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x5c8b74u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x0u32); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  if (cpu.cf || cpu.zf) { pc = 0x45ce6c; continue; }
  pc = 0x45cdf5; continue;
 }
 0x45cdf5 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edi = v; }
  pc = 0x45ce03; continue;
 }
 0x45ce03 => {
  { let v: u32 = cpu.r32(0x5c8af8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = 0x5c8a80u32.wrapping_add(cpu.eax); cpu.ebx = v; }
  { let v: u32 = 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xcu32); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x45ce68; continue; }
  pc = 0x45ce21; continue;
 }
 0x45ce21 => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x45ce68; continue; }
  pc = 0x45ce2a; continue;
 }
 0x45ce2a => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x5c8af0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x45ce42; continue; }
  pc = 0x45ce37; continue;
 }
 0x45ce37 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x45ce99; continue; }
  pc = 0x45ce42; continue;
 }
 0x45ce42 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x80u32.wrapping_add(cpu.ebx)), cpu.ecx); }
  { let v: u32 = cpu.r32(0x80u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  if (cpu.sf != cpu.of) { pc = 0x45ce5a; continue; }
  pc = 0x45ce53; continue;
 }
 0x45ce53 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x45ce99; continue; }
  pc = 0x45ce5a; continue;
 }
 0x45ce5a => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  if (cpu.sf == cpu.of) { pc = 0x45ce68; continue; }
  pc = 0x45ce61; continue;
 }
 0x45ce61 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x45ce99; continue; }
  pc = 0x45ce68; continue;
 }
 0x45ce68 => {
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.cf { cpu.poll(); pc = 0x45ce03; continue; }
  pc = 0x45ce6c; continue;
 }
 0x45ce6c => {
  { let v: u32 = cpu.r32(0x5c8a7cu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x0u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x45cf68; continue; }
  pc = 0x45ce7a; continue;
 }
 0x45ce7a => {
  { let v: u32 = cpu.r32(0x5c8b7cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5c8b80u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x47e5e4u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x5c8a7cu32, v); }
  pc = 0x45cf68; continue;
 }
 0x45ce99 => {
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
pub fn f_0045cea5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45cea5); }
 let mut pc: u32 = 0x45cea5;
 loop { match pc {
 0x45cea5 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5c8b70u32); cpu.eax = v; }
  { let v: u32 = 0x27fu32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, 0x0u32); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  if (cpu.cf || cpu.zf) { pc = 0x45cf37; continue; }
  pc = 0x45cec3; continue;
 }
 0x45cec3 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.edi = v; }
  pc = 0x45ced4; continue;
 }
 0x45ced4 => {
  { let v: u32 = cpu.r32(0x5c8a80u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = 0x5c8a80u32.wrapping_add(cpu.eax); cpu.ebx = v; }
  { let v: u32 = 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xcu32); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x45cf33; continue; }
  pc = 0x45cef2; continue;
 }
 0x45cef2 => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x45cf33; continue; }
  pc = 0x45cefb; continue;
 }
 0x45cefb => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x5c8a78u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x45cf13; continue; }
  pc = 0x45cf08; continue;
 }
 0x45cf08 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x45cf5c; continue; }
  pc = 0x45cf13; continue;
 }
 0x45cf13 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), cpu.ecx); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  if (cpu.sf != cpu.of) { pc = 0x45cf25; continue; }
  pc = 0x45cf1e; continue;
 }
 0x45cf1e => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x45cf5c; continue; }
  pc = 0x45cf25; continue;
 }
 0x45cf25 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  if (cpu.sf == cpu.of) { pc = 0x45cf33; continue; }
  pc = 0x45cf2c; continue;
 }
 0x45cf2c => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x45cf5c; continue; }
  pc = 0x45cf33; continue;
 }
 0x45cf33 => {
  { cpu.sub32(cpu.eax, cpu.edi); }
  if cpu.cf { cpu.poll(); pc = 0x45ced4; continue; }
  pc = 0x45cf37; continue;
 }
 0x45cf37 => {
  { let v: u32 = cpu.r32(0x5c8a78u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x0u32); }
  if (cpu.sf != cpu.of) { pc = 0x45cf68; continue; }
  pc = 0x45cf41; continue;
 }
 0x45cf41 => {
  { let v: u32 = cpu.r32(0x5c8b8cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5c8b90u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x47e5e0u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8a78u32, v); }
  pc = 0x45cf68; continue;
 }
 0x45cf5c => {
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
pub fn f_0045cf74(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45cf74); }
 let mut pc: u32 = 0x45cf74;
 loop { match pc {
 0x45cf74 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ebx = v; }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x45cf8f); f_0044cc10(cpu);
  { cpu.sub32(cpu.r32(0x5c8b94u32), 0x1u32); }
  if !cpu.zf { pc = 0x45cfd5; continue; }
  pc = 0x45cf98; continue;
 }
 0x45cf98 => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  cpu.push(0x45cfa8); f_0044e414(cpu);
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x5u32; cpu.ecx = v; }
  cpu.push(0x45cfb8); f_0045a39c(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x45cfc9; continue; }
  pc = 0x45cfbd; continue;
 }
 0x45cfbd => {
  { let v: u32 = 0x0u32; cpu.w32(0x5c8b94u32, v); }
  pc = 0x45cfd5; continue;
 }
 0x45cfc9 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x45cfd5; continue;
 }
 0x45cfd5 => {
  { let v: u32 = cpu.r32(0x5c8a7cu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x0u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x45d068; continue; }
  pc = 0x45cfe3; continue;
 }
 0x45cfe3 => {
  { cpu.sub32(cpu.eax, 0x0u32); }
  if (cpu.sf != cpu.of) { pc = 0x45cfef; continue; }
  pc = 0x45cfe8; continue;
 }
 0x45cfe8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45d0e2; continue;
 }
 0x45cfef => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x47e5e4u32); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x5c8a7cu32, v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x45d019; continue; }
  pc = 0x45d003; continue;
 }
 0x45d003 => {
  { let v: u32 = cpu.r32(0x5c8a7cu32); cpu.ecx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x5c8a7cu32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  pc = 0x45d019; continue;
 }
 0x45d019 => {
  { let v: u32 = cpu.sub32(cpu.edx, cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf == cpu.of) { pc = 0x45d027; continue; }
  pc = 0x45d020; continue;
 }
 0x45d020 => {
  { let v: u32 = 0x0u32; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x45d027; continue;
 }
 0x45d027 => {
  { let v: u32 = 0x1fu32; cpu.eax = v; }
  cpu.push(0x45d031); f_0045e708(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45d03c; continue; }
  pc = 0x45d035; continue;
 }
 0x45d035 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45d0e2; continue;
 }
 0x45d03c => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = 0x1fu32; cpu.eax = v; }
  cpu.push(0x45d049); f_0045e708(cpu);
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x45d054; continue; }
  pc = 0x45d04d; continue;
 }
 0x45d04d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45d0e2; continue;
 }
 0x45d054 => {
  { let v: u32 = 0x1fu32; cpu.eax = v; }
  cpu.push(0x45d05e); f_0045e708(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45d0e2; continue;
 }
 0x45d068 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x47e5e4u32); cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x5c8a7cu32, v); }
  if (cpu.sf == cpu.of) { pc = 0x45d092; continue; }
  pc = 0x45d07c; continue;
 }
 0x45d07c => {
  { let v: u32 = cpu.r32(0x5c8a7cu32); cpu.ecx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x5c8a7cu32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  pc = 0x45d092; continue;
 }
 0x45d092 => {
  { let v: u32 = cpu.r32(0x5c8a74u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = 0xfffffd80u32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x45d0ac; continue; }
  pc = 0x45d0a9; continue;
 }
 0x45d0a9 => {
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x45d0ac; continue;
 }
 0x45d0ac => {
  { let v: u32 = 0x20u32; cpu.eax = v; }
  cpu.push(0x45d0b6); f_0045e708(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45d0be; continue; }
  pc = 0x45d0ba; continue;
 }
 0x45d0ba => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45d0e2; continue;
 }
 0x45d0be => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = 0x20u32; cpu.eax = v; }
  cpu.push(0x45d0cb); f_0045e708(cpu);
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x45d0d3; continue; }
  pc = 0x45d0cf; continue;
 }
 0x45d0cf => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45d0e2; continue;
 }
 0x45d0d3 => {
  { let v: u32 = 0x20u32; cpu.eax = v; }
  cpu.push(0x45d0dd); f_0045e708(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45d0e2; continue;
 }
 0x45d0e2 => {
  { let v: u32 = cpu.r32(0x5c8a78u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x0u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x45d18f; continue; }
  pc = 0x45d0f0; continue;
 }
 0x45d0f0 => {
  { cpu.sub32(cpu.eax, 0x0u32); }
  if (cpu.sf != cpu.of) { pc = 0x45d102; continue; }
  pc = 0x45d0f5; continue;
 }
 0x45d0f5 => {
  { let v: u32 = cpu.r32(0x5c8b94u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  pc = 0x45d21d; continue;
 }
 0x45d102 => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x47e5e0u32); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.edx, cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5c8a78u32, v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x45d128; continue; }
  pc = 0x45d113; continue;
 }
 0x45d113 => {
  { let v: u32 = cpu.r32(0x5c8a78u32); cpu.edx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x5c8a78u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45d128; continue;
 }
 0x45d128 => {
  { let v: u32 = cpu.sub32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  if (cpu.sf == cpu.of) { pc = 0x45d136; continue; }
  pc = 0x45d12f; continue;
 }
 0x45d12f => {
  { let v: u32 = 0x0u32; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x45d136; continue;
 }
 0x45d136 => {
  { let v: u32 = 0x21u32; cpu.eax = v; }
  cpu.push(0x45d140); f_0045e708(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45d153; continue; }
  pc = 0x45d144; continue;
 }
 0x45d144 => {
  { let v: u32 = cpu.r32(0x5c8b94u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45d21d; continue;
 }
 0x45d153 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = 0x21u32; cpu.eax = v; }
  cpu.push(0x45d160); f_0045e708(cpu);
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x45d173; continue; }
  pc = 0x45d164; continue;
 }
 0x45d164 => {
  { let v: u32 = cpu.r32(0x5c8b94u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45d21d; continue;
 }
 0x45d173 => {
  { let v: u32 = 0x21u32; cpu.eax = v; }
  cpu.push(0x45d17d); f_0045e708(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x5c8b94u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  pc = 0x45d21d; continue;
 }
 0x45d18f => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x47e5e0u32); cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.edx, cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5c8a78u32, v); }
  if (cpu.sf == cpu.of) { pc = 0x45d1b5; continue; }
  pc = 0x45d1a0; continue;
 }
 0x45d1a0 => {
  { let v: u32 = cpu.r32(0x5c8a78u32); cpu.edx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x5c8a78u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45d1b5; continue;
 }
 0x45d1b5 => {
  { let v: u32 = cpu.r32(0x5c8a70u32); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = 0xfffffe50u32.wrapping_add(cpu.edx); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x45d1cf; continue; }
  pc = 0x45d1cc; continue;
 }
 0x45d1cc => {
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x45d1cf; continue;
 }
 0x45d1cf => {
  { let v: u32 = 0x22u32; cpu.eax = v; }
  cpu.push(0x45d1d9); f_0045e708(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45d1e9; continue; }
  pc = 0x45d1dd; continue;
 }
 0x45d1dd => {
  { let v: u32 = cpu.r32(0x5c8b94u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45d21d; continue;
 }
 0x45d1e9 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = 0x22u32; cpu.eax = v; }
  cpu.push(0x45d1f6); f_0045e708(cpu);
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x45d206; continue; }
  pc = 0x45d1fa; continue;
 }
 0x45d1fa => {
  { let v: u32 = cpu.r32(0x5c8b94u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45d21d; continue;
 }
 0x45d206 => {
  { let v: u32 = 0x22u32; cpu.eax = v; }
  cpu.push(0x45d210); f_0045e708(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x5c8b94u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  pc = 0x45d21d; continue;
 }
 0x45d21d => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45d236; continue; }
  pc = 0x45d221; continue;
 }
 0x45d221 => {
  { let v: u32 = 0x2u32; cpu.eax = v; }
  cpu.push(0x45d22b); f_0045d740(cpu);
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45d236 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.ecx); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  cpu.push(0x45d247); f_0044e350(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  cpu.poll(); pc = 0x45d221; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045d250(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45d250); }
 let mut pc: u32 = 0x45d250;
 loop { match pc {
 0x45d250 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x5c8a6cu32); cpu.eax = v; }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ebx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45d3dc; continue; }
  pc = 0x45d26a; continue;
 }
 0x45d26a => {
  cpu.push(0x45d26f); f_004529a0(cpu);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x45d3dc; continue; }
  pc = 0x45d278; continue;
 }
 0x45d278 => {
  { let v: u32 = cpu.r32(0x5c8a6cu32); cpu.eax = v; }
  cpu.push(0x45d282); f_00449e20(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45d3dc; continue; }
  pc = 0x45d28a; continue;
 }
 0x45d28a => {
  { let v: u32 = cpu.r32(0x5c8a68u32); cpu.eax = v; }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x45d29a); f_0044be14(cpu);
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c8a64u32); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if !cpu.zf { pc = 0x45d2b8; continue; }
  pc = 0x45d2a7; continue;
 }
 0x45d2a7 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c8a60u32); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if cpu.zf { pc = 0x45d3ed; continue; }
  pc = 0x45d2b8; continue;
 }
 0x45d2b8 => {
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x45d2c8); f_0044cc10(cpu);
  { let v: u32 = 0x280u32; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x5c8b78u32); cpu.ecx = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.ecx); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.esi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x45d2f1; continue; }
  pc = 0x45d2e1; continue;
 }
 0x45d2e1 => {
  { let v: u32 = cpu.r32(0x5c8a74u32); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0xfffffd80u32); cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x45d30f; continue; }
  pc = 0x45d2f1; continue;
 }
 0x45d2f1 => {
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  if (cpu.sf == cpu.of) { pc = 0x45d321; continue; }
  pc = 0x45d2f7; continue;
 }
 0x45d2f7 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45d321; continue; }
  pc = 0x45d2fb; continue;
 }
 0x45d2fb => {
  { cpu.sub32(cpu.edx, cpu.r32(0x5c8a64u32)); }
  if (cpu.sf == cpu.of) { pc = 0x45d321; continue; }
  pc = 0x45d303; continue;
 }
 0x45d303 => {
  { let v: u32 = 0x52u32; cpu.eax = v; }
  cpu.push(0x45d30d); f_0045cbfc(cpu);
  pc = 0x45d321; continue;
 }
 0x45d30f => {
  { cpu.sub32(cpu.edx, cpu.r32(0x5c8a64u32)); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x45d321; continue; }
  pc = 0x45d317; continue;
 }
 0x45d317 => {
  { let v: u32 = 0x4cu32; cpu.eax = v; }
  cpu.push(0x45d321); f_0045cbfc(cpu);
  pc = 0x45d321; continue;
 }
 0x45d321 => {
  { let v: u32 = 0x1b0u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5c8b88u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x45d34d; continue; }
  pc = 0x45d339; continue;
 }
 0x45d339 => {
  { let v: u32 = cpu.r32(0x5c8a70u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0xfffffe50u32); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (cpu.sf != cpu.of) { pc = 0x45d3a9; continue; }
  pc = 0x45d34d; continue;
 }
 0x45d34d => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45d3e8; continue; }
  pc = 0x45d355; continue;
 }
 0x45d355 => {
  { let v: u32 = cpu.r32(0x5c8a68u32); cpu.eax = v; }
  cpu.push(0x45d35f); f_0044afc4(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x5c8a68u32); cpu.eax = v; }
  cpu.push(0x45d36b); f_0044b0d0(cpu);
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5c8b84u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.edi); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x45d388; continue; }
  pc = 0x45d37e; continue;
 }
 0x45d37e => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  pc = 0x45d3c5; continue;
 }
 0x45d388 => {
  { let v: u32 = cpu.r32(0x5c8a60u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x45d398; continue; }
  pc = 0x45d393; continue;
 }
 0x45d393 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  pc = 0x45d3c5; continue;
 }
 0x45d398 => {
  { let v: u32 = 0x44u32; cpu.eax = v; }
  cpu.push(0x45d3a2); f_0045cbfc(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  pc = 0x45d3c5; continue;
 }
 0x45d3a9 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x5c8a60u32)); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x45d3b6; continue; }
  pc = 0x45d3b1; continue;
 }
 0x45d3b1 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  pc = 0x45d3c5; continue;
 }
 0x45d3b6 => {
  { let v: u32 = 0x55u32; cpu.eax = v; }
  cpu.push(0x45d3c0); f_0045cbfc(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  pc = 0x45d3c5; continue;
 }
 0x45d3c5 => {
  { let v: u32 = cpu.eax; cpu.w32(0x5c8a64u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0x5c8a60u32, v); }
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
 0x45d3dc => {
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
 0x45d3e8 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.poll(); pc = 0x45d3c5; continue;
 }
 0x45d3ed => {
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
pub fn f_0045d3fc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45d3fc); }
 let mut pc: u32 = 0x45d3fc;
 loop { match pc {
 0x45d3fc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0xfu32; cpu.eax = v; }
  cpu.push(0x45d409); f_0045e708(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x5c8b78u32, v); }
  { let v: u32 = 0x10u32; cpu.eax = v; }
  cpu.push(0x45d418); f_0045e708(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x5c8b7cu32, v); }
  { let v: u32 = 0x11u32; cpu.eax = v; }
  cpu.push(0x45d427); f_0045e708(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x5c8b80u32, v); }
  { let v: u32 = 0x12u32; cpu.eax = v; }
  cpu.push(0x45d436); f_0045e708(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x5c8b84u32, v); }
  { let v: u32 = 0x13u32; cpu.eax = v; }
  cpu.push(0x45d445); f_0045e708(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x5c8b88u32, v); }
  { let v: u32 = 0x14u32; cpu.eax = v; }
  cpu.push(0x45d454); f_0045e708(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x5c8b8cu32, v); }
  { let v: u32 = 0x15u32; cpu.eax = v; }
  cpu.push(0x45d463); f_0045e708(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x5c8b90u32, v); }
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
pub fn f_0045d474(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45d474); }
 let mut pc: u32 = 0x45d474;
 loop { match pc {
 0x45d474 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c8b80u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8a78u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8a7cu32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8a60u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8a64u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x47e5e4u32, v); }
  { let v: u32 = cpu.r32(0x5c8b90u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x47e5e0u32, v); }
  cpu.push(0x45d4a8); f_0045d3fc(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8b70u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8b74u32, v); }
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
pub fn f_0045d4c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45d4c0); }
 let mut pc: u32 = 0x45d4c0;
 loop { match pc {
 0x45d4c0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x45d4ca); f_0045c584(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  cpu.push(0x45d4d1); f_0044da90(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x5c8a70u32, v); }
  cpu.push(0x45d4db); f_0044da5c(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x5c8a74u32, v); }
  { cpu.sub32(cpu.eax, 0x280u32); }
  if !cpu.zf { pc = 0x45d4fb; continue; }
  pc = 0x45d4e8; continue;
 }
 0x45d4e8 => {
  { cpu.sub32(cpu.r32(0x5c8a70u32), 0x1b0u32); }
  if !cpu.zf { pc = 0x45d4fb; continue; }
  pc = 0x45d4f4; continue;
 }
 0x45d4f4 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x45d4fb); f_0045c3cc(cpu);
  pc = 0x45d4fb; continue;
 }
 0x45d4fb => {
  { let v: u32 = cpu.r32(0x5c8a68u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45d513; continue; }
  pc = 0x45d504; continue;
 }
 0x45d504 => {
  cpu.push(0x45d509); f_0044c418(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x5c8a68u32, v); }
  { let v: u32 = cpu.r32(0x5c8a68u32); cpu.eax = v; }
  pc = 0x45d513; continue;
 }
 0x45d513 => {
  cpu.push(0x45d518); f_00453dac(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x5c8a6cu32, v); }
  pc = 0x45d51d; continue;
 }
 0x45d51d => {
  cpu.push(0x45d522); f_0045d250(cpu);
  { let v: u32 = cpu.r32(0x5c8a7cu32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45d534; continue; }
  pc = 0x45d52b; continue;
 }
 0x45d52b => {
  { let v: u32 = cpu.r32(0x5c8a78u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45d539; continue; }
  pc = 0x45d534; continue;
 }
 0x45d534 => {
  cpu.push(0x45d539); f_0045cf74(cpu);
  pc = 0x45d539; continue;
 }
 0x45d539 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x45d545); f_0045c598(cpu);
  cpu.poll(); pc = 0x45d51d; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045d548(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45d548); }
 let mut pc: u32 = 0x45d548;
 loop { match pc {
 0x45d548 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x5c8a68u32); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if cpu.zf { pc = 0x45d57f; continue; }
  pc = 0x45d555; continue;
 }
 0x45d555 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8a68u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x5c8a60u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x5c8a64u32, v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45d570; continue; }
  pc = 0x45d56c; continue;
 }
 0x45d56c => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x45d57a; continue;
 }
 0x45d570 => {
  { let v: u32 = cpu.r32(0x5c8a68u32); cpu.eax = v; }
  cpu.push(0x45d57a); f_00453dac(cpu);
  pc = 0x45d57a; continue;
 }
 0x45d57a => {
  { let v: u32 = cpu.eax; cpu.w32(0x5c8a6cu32, v); }
  pc = 0x45d57f; continue;
 }
 0x45d57f => {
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
pub fn f_0045d588(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45d588); }
 let mut pc: u32 = 0x45d588;
 loop { match pc {
 0x45d588 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x5c8a68u32); cpu.eax = v; }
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
pub fn f_0045d59c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45d59c); }
 let mut pc: u32 = 0x45d59c;
 loop { match pc {
 0x45d59c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  if !cpu.zf { pc = 0x45d5b7; continue; }
  pc = 0x45d5af; continue;
 }
 0x45d5af => {
  { let v: u32 = cpu.r32(0x5c8b80u32); cpu.edx = v; }
  pc = 0x45d5b9; continue;
 }
 0x45d5b7 => {
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  pc = 0x45d5b9; continue;
 }
 0x45d5b9 => {
  { let v: u32 = cpu.edx; cpu.w32(0x47e5e4u32, v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45d5c8; continue; }
  pc = 0x45d5c3; continue;
 }
 0x45d5c3 => {
  { let v: u32 = cpu.r32(0x5c8b90u32); cpu.eax = v; }
  pc = 0x45d5c8; continue;
 }
 0x45d5c8 => {
  { let v: u32 = cpu.eax; cpu.w32(0x47e5e0u32, v); }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x45d5dd); f_0044cc10(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.edx); cpu.ebx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x5c8a7cu32, v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x5c8a78u32, v); }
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
pub fn f_0045d600(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45d600); }
 let mut pc: u32 = 0x45d600;
 loop { match pc {
 0x45d600 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8a78u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8a7cu32, v); }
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
pub fn f_0045d618(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45d618); }
 let mut pc: u32 = 0x45d618;
 loop { match pc {
 0x45d618 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = 0x5c8a80u32; cpu.esi = v; }
  { let v: u32 = 0x114u32; cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x45d63a; continue; }
  pc = 0x45d638; continue;
 }
 0x45d638 => {
  { cpu.movs(1, true); }
  pc = 0x45d63a; continue;
 }
 0x45d63a => {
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
pub fn f_0045d648(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45d648); }
 let mut pc: u32 = 0x45d648;
 loop { match pc {
 0x45d648 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x5c8a80u32; cpu.edi = v; }
  { let v: u32 = 0x114u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x45d66a; continue; }
  pc = 0x45d668; continue;
 }
 0x45d668 => {
  { cpu.movs(1, true); }
  pc = 0x45d66a; continue;
 }
 0x45d66a => {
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
pub fn f_0045d678(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45d678); }
 let mut pc: u32 = 0x45d678;
 loop { match pc {
 0x45d678 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  if !cpu.zf { pc = 0x45d6b4; continue; }
  pc = 0x45d68f; continue;
 }
 0x45d68f => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x45d6b4; continue; }
  pc = 0x45d693; continue;
 }
 0x45d693 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x45d6b4; continue; }
  pc = 0x45d697; continue;
 }
 0x45d697 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x45d6b4; continue; }
  pc = 0x45d69b; continue;
 }
 0x45d69b => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x45d6b4; continue; }
  pc = 0x45d69f; continue;
 }
 0x45d69f => {
  { let v: u32 = cpu.edi; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  if !cpu.zf { pc = 0x45d6b4; continue; }
  pc = 0x45d6ac; continue;
 }
 0x45d6ac => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x45d70a; continue; }
  pc = 0x45d6b4; continue;
 }
 0x45d6b4 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45d6bd; continue; }
  pc = 0x45d6b8; continue;
 }
 0x45d6b8 => {
  { let v: u32 = cpu.eax; cpu.w32(0x5c8b78u32, v); }
  pc = 0x45d6bd; continue;
 }
 0x45d6bd => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x45d6c7; continue; }
  pc = 0x45d6c1; continue;
 }
 0x45d6c1 => {
  { let v: u32 = cpu.edx; cpu.w32(0x5c8b7cu32, v); }
  pc = 0x45d6c7; continue;
 }
 0x45d6c7 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x45d6d1; continue; }
  pc = 0x45d6cb; continue;
 }
 0x45d6cb => {
  { let v: u32 = cpu.ecx; cpu.w32(0x5c8b80u32, v); }
  pc = 0x45d6d1; continue;
 }
 0x45d6d1 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x45d6db; continue; }
  pc = 0x45d6d5; continue;
 }
 0x45d6d5 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x5c8b84u32, v); }
  pc = 0x45d6db; continue;
 }
 0x45d6db => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x45d6e5; continue; }
  pc = 0x45d6df; continue;
 }
 0x45d6df => {
  { let v: u32 = cpu.edi; cpu.w32(0x5c8b88u32, v); }
  pc = 0x45d6e5; continue;
 }
 0x45d6e5 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45d6f4; continue; }
  pc = 0x45d6ec; continue;
 }
 0x45d6ec => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8b8cu32, v); }
  pc = 0x45d6f4; continue;
 }
 0x45d6f4 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x45d6fe; continue; }
  pc = 0x45d6f8; continue;
 }
 0x45d6f8 => {
  { let v: u32 = cpu.esi; cpu.w32(0x5c8b90u32, v); }
  pc = 0x45d6fe; continue;
 }
 0x45d6fe => {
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
 0x45d70a => {
  cpu.push(0x45d70f); f_0045d3fc(cpu);
  cpu.poll(); pc = 0x45d6fe; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045d714(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45d714); }
 let mut pc: u32 = 0x45d714;
 loop { match pc {
 0x45d714 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x5c8a7cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5c8a78u32); cpu.eax = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x45d72a; continue; }
  pc = 0x45d726; continue;
 }
 0x45d726 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45d73a; continue; }
  pc = 0x45d72a; continue;
 }
 0x45d72a => {
  { let v: u32 = 0x1u32; cpu.edx = v; }
  pc = 0x45d72f; continue;
 }
 0x45d72f => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45d73a => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.poll(); pc = 0x45d72f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045d740(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45d740); }
 let mut pc: u32 = 0x45d740;
 loop { match pc {
 0x45d740 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x20u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.ebx, 0x8u32); }
  if (cpu.sf != cpu.of) { pc = 0x45d79f; continue; }
  pc = 0x45d757; continue;
 }
 0x45d757 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47e66bu32; cpu.edx = v; }
  { let v = 0x244u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47e650u32; cpu.push(v); }
  cpu.push(0x45d76f); f_00442884(cpu);
  { let v: u32 = 0x47e66bu32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x244u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47e67eu32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x45d78d); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45d79f); f_0043e9ec(cpu);
  pc = 0x45d79f; continue;
 }
 0x45d79f => {
  { let v: u32 = 0x5c8a20u32.wrapping_add(cpu.ebx.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c8a20u32.wrapping_add(cpu.ebx.wrapping_mul(8))); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x45d7ba; continue;
 }
 0x45d7ba => {
  { let v: u32 = cpu.r32(0x5c8a24u32.wrapping_add(cpu.ebx.wrapping_mul(8))); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x45d813; continue; }
  pc = 0x45d7c9; continue;
 }
 0x45d7c9 => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x5c8a20u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.edi, cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.ecx, cpu.edx); cpu.ecx = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x47e630u32.wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.edi; cpu.idiv32(v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  cpu.push(0x45d813); f_0044cb18(cpu);
  pc = 0x45d813; continue;
 }
 0x45d813 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x8u32); cpu.esi = v; }
  { cpu.sub32(cpu.ebx, 0x8u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x45d7ba; continue; }
  pc = 0x45d81c; continue;
 }
 0x45d81c => {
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
pub fn f_0045d828(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45d828); }
 let mut pc: u32 = 0x45d828;
 loop { match pc {
 0x45d828 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x5c8a20u32; cpu.edi = v; }
  { let v: u32 = 0x40u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x45d84a; continue; }
  pc = 0x45d848; continue;
 }
 0x45d848 => {
  { cpu.movs(1, true); }
  pc = 0x45d84a; continue;
 }
 0x45d84a => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8a34u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8a30u32, v); }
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
pub fn f_0045d868(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45d868); }
 let mut pc: u32 = 0x45d868;
 loop { match pc {
 0x45d868 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = 0x5c8a20u32; cpu.esi = v; }
  { let v: u32 = 0x40u32; cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x45d88a; continue; }
  pc = 0x45d888; continue;
 }
 0x45d888 => {
  { cpu.movs(1, true); }
  pc = 0x45d88a; continue;
 }
 0x45d88a => {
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
pub fn f_0045d898(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45d898); }
 let mut pc: u32 = 0x45d898;
 loop { match pc {
 0x45d898 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { cpu.sub32(cpu.ebx, 0x8u32); }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  if (cpu.sf != cpu.of) { pc = 0x45d8f5; continue; }
  pc = 0x45d8ad; continue;
 }
 0x45d8ad => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47e66bu32; cpu.edx = v; }
  { let v = 0x274u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47e650u32; cpu.push(v); }
  cpu.push(0x45d8c5); f_00442884(cpu);
  { let v: u32 = 0x47e66bu32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x274u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47e67eu32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x45d8e3); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45d8f5); f_0043e9ec(cpu);
  pc = 0x45d8f5; continue;
 }
 0x45d8f5 => {
  { cpu.sub32(cpu.ebx, 0x2u32); }
  if !cpu.zf { pc = 0x45d912; continue; }
  pc = 0x45d8fa; continue;
 }
 0x45d8fa => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x45d906; continue;
 }
 0x45d906 => {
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
 0x45d912 => {
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x45d922); f_0044cc10(cpu);
  { let v: u32 = cpu.r32(0x47e630u32.wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x45d934); f_0044cc10(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.poll(); pc = 0x45d906; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045d950(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45d950); }
 let mut pc: u32 = 0x45d950;
 loop { match pc {
 0x45d950 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x45d960); f_00440f70(cpu);
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { cpu.sub32(cpu.ebx, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x45d976; continue; }
  pc = 0x45d966; continue;
 }
 0x45d966 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x45d985; continue; }
  pc = 0x45d96d; continue;
 }
 0x45d96d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if !cpu.zf { cpu.poll(); pc = 0x45d966; continue; }
  pc = 0x45d976; continue;
 }
 0x45d976 => {
  { let v: u32 = cpu.edx.wrapping_add(0x8u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45d985 => {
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
pub fn f_0045d994(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45d994); }
 let mut pc: u32 = 0x45d994;
 loop { match pc {
 0x45d994 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x45d9a0); f_00440f70(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  cpu.push(0x45d9a8); f_00440f70(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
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
pub fn f_0045d9b4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45d9b4); }
 let mut pc: u32 = 0x45d9b4;
 loop { match pc {
 0x45d9b4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { cpu.sub32(cpu.esi, 0xau32); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x45d9ce; continue; }
  pc = 0x45d9c9; continue;
 }
 0x45d9c9 => {
  { let v: u32 = 0xau32; cpu.esi = v; }
  pc = 0x45d9ce; continue;
 }
 0x45d9ce => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x33340020u32; cpu.edx = v; }
  cpu.push(0x45d9da); f_0045d950(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x45da4e; continue; }
  pc = 0x45d9e4; continue;
 }
 0x45d9e4 => {
  { cpu.sub32(cpu.ebx, 0x2u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x45da0f; continue; }
  pc = 0x45d9e9; continue;
 }
 0x45d9e9 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x45da36; continue; }
  pc = 0x45d9f1; continue;
 }
 0x45d9f1 => {
  { cpu.sub32(cpu.ebx, 0x1u32); }
  if cpu.zf { pc = 0x45da1b; continue; }
  pc = 0x45d9f6; continue;
 }
 0x45d9f6 => {
  { let v: u32 = cpu.ecx.wrapping_add(0x14u32); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x45da0e; continue; }
  pc = 0x45da0c; continue;
 }
 0x45da0c => {
  { cpu.movs(1, true); }
  pc = 0x45da0e; continue;
 }
 0x45da0e => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  pc = 0x45da0f; continue;
 }
 0x45da0f => {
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
 0x45da1b => {
  { let v: u32 = cpu.ecx.wrapping_add(0xau32); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x45da33; continue; }
  pc = 0x45da31; continue;
 }
 0x45da31 => {
  { cpu.movs(1, true); }
  pc = 0x45da33; continue;
 }
 0x45da33 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.poll(); pc = 0x45da0f; continue;
 }
 0x45da36 => {
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x45da4b; continue; }
  pc = 0x45da49; continue;
 }
 0x45da49 => {
  { cpu.movs(1, true); }
  pc = 0x45da4b; continue;
 }
 0x45da4b => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.poll(); pc = 0x45da0f; continue;
 }
 0x45da4e => {
  { let v: u32 = 0x47e6a0u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x45da60); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  cpu.poll(); pc = 0x45d9e4; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045da70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45da70); }
 let mut pc: u32 = 0x45da70;
 loop { match pc {
 0x45da70 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x45da9f; continue; }
  pc = 0x45da78; continue;
 }
 0x45da78 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45da91; continue; }
  pc = 0x45da7c; continue;
 }
 0x45da7c => {
  { let v: u32 = 0x5c8bccu32; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0xcu32; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x45da88; continue;
 }
 0x45da88 => {
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45da91 => {
  { let v: u32 = 0x5c8bd8u32; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0xcu32; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  cpu.poll(); pc = 0x45da88; continue;
 }
 0x45da9f => {
  { let v: u32 = 0x47e6c4u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x45daae); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x45da88; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045dab0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45dab0); }
 let mut pc: u32 = 0x45dab0;
 loop { match pc {
 0x45dab0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x45dc07; continue; }
  pc = 0x45dabc; continue;
 }
 0x45dabc => {
  cpu.push(0x45dac1); f_0045b140(cpu);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x45dbf9; continue; }
  pc = 0x45daca; continue;
 }
 0x45daca => {
  { let v: u32 = cpu.r32(0x5c8bc0u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45dbe0; continue; }
  pc = 0x45dad7; continue;
 }
 0x45dad7 => {
  cpu.push(0x45dadc); f_0044004c(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45dbeb; continue; }
  pc = 0x45dae4; continue;
 }
 0x45dae4 => {
  { let v: u32 = cpu.r32(0x47e6c0u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45db2c; continue; }
  pc = 0x45daed; continue;
 }
 0x45daed => {
  { let v: u32 = cpu.r32(0x5c8bc8u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x45db0b; continue; }
  pc = 0x45daf8; continue;
 }
 0x45daf8 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45db0b; continue; }
  pc = 0x45dafc; continue;
 }
 0x45dafc => {
  { let v: u32 = 0x1u32; cpu.w32(0x47e6c0u32, v); }
  pc = 0x45dbe0; continue;
 }
 0x45db0b => {
  { let v: u32 = 0x6u32; cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x47e6c0u32, v); }
  cpu.push(0x45db1d); f_0044f9e4(cpu);
  { let v: u32 = 0x6u32; cpu.eax = v; }
  cpu.push(0x45db27); f_0044537c(cpu);
  pc = 0x45dbe0; continue;
 }
 0x45db2c => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x47e6c0u32, v); }
  if cpu.zf { pc = 0x45db3e; continue; }
  pc = 0x45db34; continue;
 }
 0x45db34 => {
  cpu.push(0x45db39); f_00445370(cpu);
  pc = 0x45dbe0; continue;
 }
 0x45db3e => {
  { let v: u32 = cpu.r32(0x5c8bc0u32); cpu.eax = v; }
  cpu.push(0x45db48); f_00440ef0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45db56; continue; }
  pc = 0x45db4c; continue;
 }
 0x45db4c => {
  { let v: u32 = 0x0u32; cpu.w32(0x5c8bbcu32, v); }
  pc = 0x45db56; continue;
 }
 0x45db56 => {
  { let v: u32 = cpu.r32(0x5c8bbcu32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45db82; continue; }
  pc = 0x45db5f; continue;
 }
 0x45db5f => {
  { let v: u32 = cpu.r32(0x5be720u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45db82; continue; }
  pc = 0x45db68; continue;
 }
 0x45db68 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  cpu.push(0x45db6f); f_00423d0a(cpu);
  { let v: u32 = cpu.r32(0x5c8bc0u32); cpu.eax = v; }
  cpu.push(0x45db79); f_00440ef0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45db82; continue; }
  pc = 0x45db7d; continue;
 }
 0x45db7d => {
  cpu.push(0x45db82); f_0044d70c(cpu);
  pc = 0x45db82; continue;
 }
 0x45db82 => {
  { let v: u32 = cpu.r32(0x5c8bc0u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c8bc4u32); cpu.edx = v; }
  cpu.push(0x45db92); f_0045bd58(cpu);
  { let v: u32 = cpu.r32(0x5c8bbcu32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45dba4; continue; }
  pc = 0x45db9b; continue;
 }
 0x45db9b => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  cpu.push(0x45dba2); f_00423d0a(cpu);
  pc = 0x45dbb6; continue;
 }
 0x45dba4 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5c8bbcu32, v); }
  cpu.push(0x45dbb6); f_0044d6a8(cpu);
  pc = 0x45dbb6; continue;
 }
 0x45dbb6 => {
  { let v: u32 = cpu.r32(0x5c8bc8u32); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5c8bc0u32, v); }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x45dbd6; continue; }
  pc = 0x45dbc9; continue;
 }
 0x45dbc9 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45dbd6; continue; }
  pc = 0x45dbcd; continue;
 }
 0x45dbcd => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  cpu.push(0x45dbd4); f_0044d7c0(cpu);
  pc = 0x45dbe0; continue;
 }
 0x45dbd6 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.push(0x45dbe0); f_0044d7c0(cpu);
  pc = 0x45dbe0; continue;
 }
 0x45dbe0 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45dbeb => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45dbf9 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45dc07 => {
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x47e6c0u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x5c8bd8u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x5c8bccu32, v); }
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
pub fn f_0045dc2c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45dc2c); }
 let mut pc: u32 = 0x45dc2c;
 loop { match pc {
 0x45dc2c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x5c8bb8u32); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  if !cpu.zf { pc = 0x45dc4c; continue; }
  pc = 0x45dc47; continue;
 }
 0x45dc47 => {
  cpu.push(0x45dc4c); f_0045b8a0(cpu);
  pc = 0x45dc4c; continue;
 }
 0x45dc4c => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x45dc53); f_004415a4(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x45dc5a); f_0043ff94(cpu);
  { cpu.sub32(cpu.edi, cpu.eax); }
  if !cpu.zf { pc = 0x45dd83; continue; }
  pc = 0x45dc62; continue;
 }
 0x45dc62 => {
  { cpu.and32(cpu.esi, 0xf000u32); }
  if !cpu.zf { pc = 0x45dce5; continue; }
  pc = 0x45dc6e; continue;
 }
 0x45dc6e => {
  { let v: u32 = cpu.r32(0x5c8bd8u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45dcbc; continue; }
  pc = 0x45dc77; continue;
 }
 0x45dc77 => {
  { cpu.sub32(cpu.r32(0x5c8bb8u32), 0x1u32); }
  if cpu.zf { pc = 0x45dcbc; continue; }
  pc = 0x45dc80; continue;
 }
 0x45dc80 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5c8bd0u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x5c8bd8u32, v); }
  { let v: u32 = cpu.r32(0x5c8bdcu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5c8be0u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5c8bc4u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x5c8bc8u32, v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x5c8bccu32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0x5c8bd4u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8bc0u32, v); }
  pc = 0x45dcd9; continue;
 }
 0x45dcbc => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8bc4u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x5c8bbcu32, v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x5c8bc0u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0x5c8bc8u32, v); }
  pc = 0x45dcd9; continue;
 }
 0x45dcd9 => {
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
 0x45dce5 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8bd0u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x5c8bd4u32, v); }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c8bb0u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8bb4u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x5c8bc0u32, v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x5c8bccu32, v); }
  { let v: u32 = 0xfffff000u32; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.esi); cpu.eax = v; }
  if !cpu.zf { pc = 0x45dd26; continue; }
  pc = 0x45dd1a; continue;
 }
 0x45dd1a => {
  { let v: u32 = 0x4u32; cpu.w32(0x5c8bc4u32, v); }
  pc = 0x45dd62; continue;
 }
 0x45dd26 => {
  { let v: u32 = 0xffffe000u32; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.esi); cpu.eax = v; }
  if !cpu.zf { pc = 0x45dd3b; continue; }
  pc = 0x45dd2f; continue;
 }
 0x45dd2f => {
  { let v: u32 = 0x3u32; cpu.w32(0x5c8bc4u32, v); }
  pc = 0x45dd62; continue;
 }
 0x45dd3b => {
  { let v: u32 = 0xffffc000u32; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.esi); cpu.eax = v; }
  if !cpu.zf { pc = 0x45dd50; continue; }
  pc = 0x45dd44; continue;
 }
 0x45dd44 => {
  { let v: u32 = 0x2u32; cpu.w32(0x5c8bc4u32, v); }
  pc = 0x45dd62; continue;
 }
 0x45dd50 => {
  { let v: u32 = cpu.add32(cpu.esi, 0xffff8000u32); cpu.esi = v; }
  if !cpu.zf { pc = 0x45dd62; continue; }
  pc = 0x45dd58; continue;
 }
 0x45dd58 => {
  { let v: u32 = 0x1u32; cpu.w32(0x5c8bc4u32, v); }
  pc = 0x45dd62; continue;
 }
 0x45dd62 => {
  { let v: u32 = 0x2u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5c8bc4u32); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5c8bc8u32, v); }
  cpu.push(0x45dd77); f_004402dc(cpu);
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
 0x45dd83 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5c8bd0u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x5c8bb4u32, v); }
  { let v: u32 = cpu.r32(0x5c8bb0u32); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x5c8bccu32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x5c8bc0u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0x5c8bd4u32, v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x45ddb3); f_004415a4(cpu);
  { let v: u32 = cpu.eax.wrapping_add(0xffffffd0u32); cpu.eax = v; }
  { let v: u32 = 0x2u32; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8bc4u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x5c8bc8u32, v); }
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
pub fn f_0045ddd4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45ddd4); }
 let mut pc: u32 = 0x45ddd4;
 loop { match pc {
 0x45ddd4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8bb8u32, v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45dde5; continue; }
  pc = 0x45dde0; continue;
 }
 0x45dde0 => {
  cpu.push(0x45dde5); f_0045b8a0(cpu);
  pc = 0x45dde5; continue;
 }
 0x45dde5 => {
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
pub fn f_0045ddf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45ddf0); }
 let mut pc: u32 = 0x45ddf0;
 loop { match pc {
 0x45ddf0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x5c8bb4u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x2u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x45de34; continue; }
  pc = 0x45ddfd; continue;
 }
 0x45ddfd => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45de06; continue; }
  pc = 0x45de01; continue;
 }
 0x45de01 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x45de3d; continue; }
  pc = 0x45de06; continue;
 }
 0x45de06 => {
  cpu.push(0x45de0b); f_0045b8a0(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c8bccu32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8bccu32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x5c8bc0u32, v); }
  { let v: u32 = cpu.r32(0x5c8bd0u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c8bd4u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8bc4u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x5c8bc8u32, v); }
  pc = 0x45de34; continue;
 }
 0x45de34 => {
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45de3d => {
  { let v: u32 = 0xfffffffeu32; cpu.eax = v; }
  cpu.push(0x45de47); f_0045b698(cpu);
  cpu.poll(); pc = 0x45de34; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045de4c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45de4c); }
 let mut pc: u32 = 0x45de4c;
 loop { match pc {
 0x45de4c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8bb0u32, v); }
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
pub fn f_0045de60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45de60); }
 let mut pc: u32 = 0x45de60;
 loop { match pc {
 0x45de60 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8bc4u32, v); }
  { let v: u32 = cpu.r32(0x5c8bb0u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5c8bc0u32, v); }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5c8bb4u32, v); }
  { let v: u32 = 0x2u32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5c8bc8u32, v); }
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
pub fn f_0045de94(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45de94); }
 let mut pc: u32 = 0x45de94;
 loop { match pc {
 0x45de94 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x45dec2; continue; }
  pc = 0x45dea4; continue;
 }
 0x45dea4 => {
  { let v: u32 = cpu.r32(0x5c8bd8u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45dec2; continue; }
  pc = 0x45dead; continue;
 }
 0x45dead => {
  { let v: u32 = 0x47e6ceu32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x45debf); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x45dec2; continue;
 }
 0x45dec2 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x5c8bd8u32, v); }
  { let v: u32 = cpu.esi; cpu.w32(0x5c8bdcu32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x5c8be0u32, v); }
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
pub fn f_0045dee0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45dee0); }
 let mut pc: u32 = 0x45dee0;
 loop { match pc {
 0x45dee0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x5c8bccu32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45defb; continue; }
  pc = 0x45deec; continue;
 }
 0x45deec => {
  { let v: u32 = 0x47e6f0u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45defb); f_0043e9ec(cpu);
  pc = 0x45defb; continue;
 }
 0x45defb => {
  cpu.push(0x45df00); f_0045b8a0(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c8bccu32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8bccu32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x5c8bc0u32, v); }
  { let v: u32 = cpu.r32(0x5c8bd0u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c8bd4u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8bc4u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x5c8bc8u32, v); }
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
pub fn f_0045df40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45df40); }
 let mut pc: u32 = 0x45df40;
 loop { match pc {
 0x45df40 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0x10u32; cpu.ecx = v; }
  cpu.push(0x45df5f); f_0044fc4c(cpu);
  { let v: u32 = cpu.r32(0x5c8c00u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45df77; continue; }
  pc = 0x45df68; continue;
 }
 0x45df68 => {
  cpu.push(0x45df6d); f_004284b8(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x5c8c00u32, v); }
  pc = 0x45df77; continue;
 }
 0x45df77 => {
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x45df81); f_0043d5d0(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0x5c8bfcu32; cpu.push(v); }
  cpu.push(0x45df92); f_0046495d(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x45dfc5; continue; }
  pc = 0x45df9a; continue;
 }
 0x45df9a => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x45dfa7); f_004648e5(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = 0x5c8bfcu32; cpu.push(v); }
  cpu.push(0x45dfb9); f_0046495d(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x45e136; continue; }
  pc = 0x45dfc5; continue;
 }
 0x45dfc5 => {
  { let v: u32 = cpu.r32(0x5c8bfcu32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x33340001u32); }
  if cpu.zf { pc = 0x45dfde; continue; }
  pc = 0x45dfd2; continue;
 }
 0x45dfd2 => {
  { cpu.sub32(cpu.eax, 0x33340022u32); }
  if !cpu.zf { pc = 0x45e125; continue; }
  pc = 0x45dfde; continue;
 }
 0x45dfde => {
  { cpu.sub32(cpu.eax, 0x33340022u32); }
  if cpu.zf { pc = 0x45dfea; continue; }
  pc = 0x45dfe6; continue;
 }
 0x45dfe6 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x45dfef; continue;
 }
 0x45dfea => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x45dfef; continue;
 }
 0x45dfef => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8bf8u32, v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x45e001); f_004648e5(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x45e00a); f_0046494b(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8bfcu32, v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x45e01c); f_004648e5(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x5c8c00u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45e09e; continue; }
  pc = 0x45e02c; continue;
 }
 0x45e02c => {
  { let v: u32 = 0x47e710u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c8bfcu32); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x45e041); f_00427ff8(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x5c8c00u32, v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45e051; continue; }
  pc = 0x45e04a; continue;
 }
 0x45e04a => {
  { let v: u32 = cpu.r32(0x5c8c00u32); cpu.eax = v; }
  pc = 0x45e09e; continue;
 }
 0x45e051 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47e736u32; cpu.edx = v; }
  { let v = 0xccu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47e71bu32; cpu.push(v); }
  cpu.push(0x45e069); f_00442884(cpu);
  { let v: u32 = 0x47e736u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0xccu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47e749u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x45e087); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45e099); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0x5c8c00u32); cpu.eax = v; }
  pc = 0x45e09e; continue;
 }
 0x45e09e => {
  { let v: u32 = cpu.r32(0x5c8bfcu32); cpu.edx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x45e0ae); f_0046495d(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x5c8bfcu32); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if cpu.zf { pc = 0x45e10f; continue; }
  pc = 0x45e0bf; continue;
 }
 0x45e0bf => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x4u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x45e0cc); f_004648e5(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x5c8bfcu32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x5c8c00u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x45e0e3); f_0046495d(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x5c8bfcu32); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if cpu.zf { pc = 0x45e10f; continue; }
  pc = 0x45e0f0; continue;
 }
 0x45e0f0 => {
  { let v: u32 = 0x47e760u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x45e0ff); f_00464975(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = 0x8u32; cpu.eax = v; }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  cpu.push(0x45e10f); f_0043e9ec(cpu);
  pc = 0x45e10f; continue;
 }
 0x45e10f => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x45e118); f_00464915(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x45e11b; continue;
 }
 0x45e11b => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45e125 => {
  { let v: u32 = 0x47e762u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x45e134); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x45e11b; continue;
 }
 0x45e136 => {
  { let v: u32 = 0x8u32; cpu.eax = v; }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  cpu.push(0x45e143); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x45dfc5; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045e148(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45e148); }
 let mut pc: u32 = 0x45e148;
 loop { match pc {
 0x45e148 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  cpu.push(0x45e150); f_00450228(cpu);
  cpu.push(0x45e155); f_0045df40(cpu);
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
pub fn f_0045e160(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45e160); }
 let mut pc: u32 = 0x45e160;
 loop { match pc {
 0x45e160 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x3fu32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.sar32(cpu.edi, 5u32); cpu.edi = v; }
  { let v: u32 = cpu.shr32(cpu.edi, 26u32); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x5c8c00u32); cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 6u32); cpu.edx = v; }
  { cpu.sub32(cpu.eax, 0x0u32); }
  if (cpu.sf != cpu.of) { pc = 0x45e306; continue; }
  pc = 0x45e194; continue;
 }
 0x45e194 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.edx); cpu.edi = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x45e20f; continue; }
  pc = 0x45e19f; continue;
 }
 0x45e19f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x33340001u32); }
  if cpu.zf { pc = 0x45e1fa; continue; }
  pc = 0x45e1aa; continue;
 }
 0x45e1aa => {
  { cpu.sub32(cpu.eax, 0x33340022u32); }
  if cpu.zf { pc = 0x45e1fa; continue; }
  pc = 0x45e1b2; continue;
 }
 0x45e1b2 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47e736u32; cpu.edx = v; }
  { let v = 0x110u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47e71bu32; cpu.push(v); }
  cpu.push(0x45e1ca); f_00442884(cpu);
  { let v: u32 = 0x47e736u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x110u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47e749u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x45e1e8); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45e1fa); f_0043e9ec(cpu);
  pc = 0x45e1fa; continue;
 }
 0x45e1fa => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(1))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45e2f8; continue; }
  pc = 0x45e206; continue;
 }
 0x45e206 => {
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x45e19f; continue; }
  pc = 0x45e20f; continue;
 }
 0x45e20f => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(1)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45e2dc; continue; }
  pc = 0x45e221; continue;
 }
 0x45e221 => {
  { let v: u32 = cpu.r32(0x5c8bfcu32); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x5c8c00u32); cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  pc = 0x45e231; continue;
 }
 0x45e231 => {
  { cpu.sub32(cpu.eax, cpu.edi); }
  if !cpu.cf { pc = 0x45e2ea; continue; }
  pc = 0x45e239; continue;
 }
 0x45e239 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = 0x80u32; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx & cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xffu32; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x45e2cb; continue; }
  pc = 0x45e252; continue;
 }
 0x45e252 => {
  { cpu.sub32(cpu.edx, 0x80u32); }
  if cpu.zf { pc = 0x45e2c0; continue; }
  pc = 0x45e25e; continue;
 }
 0x45e25e => {
  { cpu.sub32(cpu.edx, 0x90u32); }
  if cpu.zf { pc = 0x45e2b2; continue; }
  pc = 0x45e26a; continue;
 }
 0x45e26a => {
  { let v: u32 = cpu.edx & 0xffffff7fu32; cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x45e2cf; continue; }
  pc = 0x45e27c; continue;
 }
 0x45e27c => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x45e27e; continue;
 }
 0x45e27e => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.edx, 0x80u32); }
  if cpu.zf { pc = 0x45e2a2; continue; }
  pc = 0x45e288; continue;
 }
 0x45e288 => {
  { cpu.sub32(cpu.edx, 0x90u32); }
  if cpu.zf { pc = 0x45e296; continue; }
  pc = 0x45e290; continue;
 }
 0x45e290 => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(1)); cpu.eax = v; }
  pc = 0x45e2a9; continue;
 }
 0x45e296 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x102u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.eax = v; }
  pc = 0x45e2a9; continue;
 }
 0x45e2a2 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x2u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.eax = v; }
  pc = 0x45e2a9; continue;
 }
 0x45e2a9 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { cpu.poll(); pc = 0x45e27e; continue; }
  pc = 0x45e2b0; continue;
 }
 0x45e2b0 => {
  pc = 0x45e2cf; continue;
 }
 0x45e2b2 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x102u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.eax = v; }
  pc = 0x45e2cf; continue;
 }
 0x45e2c0 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x2u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.eax = v; }
  pc = 0x45e2cf; continue;
 }
 0x45e2cb => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(1)); cpu.eax = v; }
  pc = 0x45e2cf; continue;
 }
 0x45e2cf => {
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { cpu.poll(); pc = 0x45e231; continue; }
  pc = 0x45e2da; continue;
 }
 0x45e2da => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  pc = 0x45e2dc; continue;
 }
 0x45e2dc => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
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
 0x45e2ea => {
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
 0x45e2f8 => {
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
 0x45e306 => {
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x3fu32; cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x45e194; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045e318(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45e318); }
 let mut pc: u32 = 0x45e318;
 loop { match pc {
 0x45e318 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5c8bf4u32, v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x5c8bf0u32, v); }
  cpu.push(0x45e33c); f_0045e160(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x45e4c6; continue; }
  pc = 0x45e348; continue;
 }
 0x45e348 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x80u32; cpu.esi = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi & cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  { let v: u32 = cpu.ebx & 0xffu32; cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  if cpu.zf { pc = 0x45e415; continue; }
  pc = 0x45e369; continue;
 }
 0x45e369 => {
  { cpu.sub32(cpu.eax, 0x80u32); }
  if cpu.zf { pc = 0x45e40b; continue; }
  pc = 0x45e375; continue;
 }
 0x45e375 => {
  { cpu.sub32(cpu.eax, 0x90u32); }
  if cpu.zf { pc = 0x45e3fb; continue; }
  pc = 0x45e381; continue;
 }
 0x45e381 => {
  { let v: u32 = cpu.eax & 0xffffff7fu32; cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x45e458; continue; }
  pc = 0x45e38f; continue;
 }
 0x45e38f => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45e3cd; continue; }
  pc = 0x45e399; continue;
 }
 0x45e399 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x45e39b; continue;
 }
 0x45e39b => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.eax, 0x80u32); }
  if cpu.zf { pc = 0x45e3bf; continue; }
  pc = 0x45e3a5; continue;
 }
 0x45e3a5 => {
  { cpu.sub32(cpu.eax, 0x90u32); }
  if cpu.zf { pc = 0x45e3b3; continue; }
  pc = 0x45e3ad; continue;
 }
 0x45e3ad => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.edx = v; }
  pc = 0x45e3c6; continue;
 }
 0x45e3b3 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = 0x102u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(1)); cpu.edx = v; }
  pc = 0x45e3c6; continue;
 }
 0x45e3bf => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = 0x2u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(1)); cpu.edx = v; }
  pc = 0x45e3c6; continue;
 }
 0x45e3c6 => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { cpu.poll(); pc = 0x45e39b; continue; }
  pc = 0x45e3cd; continue;
 }
 0x45e3cd => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.eax, 0x80u32); }
  if cpu.zf { pc = 0x45e3f3; continue; }
  pc = 0x45e3d9; continue;
 }
 0x45e3d9 => {
  { cpu.sub32(cpu.eax, 0x90u32); }
  if cpu.zf { pc = 0x45e3e5; continue; }
  pc = 0x45e3e1; continue;
 }
 0x45e3e1 => {
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x45e417; continue;
 }
 0x45e3e5 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.edx)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x100u32); cpu.ebx = v; }
  pc = 0x45e417; continue;
 }
 0x45e3f3 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.edx)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  pc = 0x45e417; continue;
 }
 0x45e3fb => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.ecx)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ebx.wrapping_add(0x100u32); cpu.ebx = v; }
  pc = 0x45e417; continue;
 }
 0x45e40b => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.ecx)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  pc = 0x45e417; continue;
 }
 0x45e415 => {
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x45e417; continue;
 }
 0x45e417 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x45e4a4; continue; }
  pc = 0x45e41f; continue;
 }
 0x45e41f => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x45e472; continue; }
  pc = 0x45e42a; continue;
 }
 0x45e42a => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x45e441; continue; }
  pc = 0x45e43f; continue;
 }
 0x45e43f => {
  { cpu.movs(1, true); }
  pc = 0x45e441; continue;
 }
 0x45e441 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ebx.wrapping_mul(1)), v); }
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
 0x45e458 => {
  { let v: u32 = 0x47e79bu32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x45e46a); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  cpu.poll(); pc = 0x45e38f; continue;
 }
 0x45e472 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x45e48b; continue; }
  pc = 0x45e489; continue;
 }
 0x45e489 => {
  { cpu.movs(1, true); }
  pc = 0x45e48b; continue;
 }
 0x45e48b => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8) ^ (cpu.ecx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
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
 0x45e4a4 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = 0x47e7bau32; cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x45e4ae; continue;
 }
 0x45e4ae => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x45e4ae; continue; }
  pc = 0x45e4b8; continue;
 }
 0x45e4b8 => {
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
 0x45e4c6 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = 0x47e789u32; cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x45e4d0; continue;
 }
 0x45e4d0 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x45e4d0; continue; }
  pc = 0x45e4da; continue;
 }
 0x45e4da => {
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
pub fn f_0045e4e8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45e4e8); }
 let mut pc: u32 = 0x45e4e8;
 loop { match pc {
 0x45e4e8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x45e506); f_0045e318(cpu);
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
pub fn f_0045e514(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45e514); }
 let mut pc: u32 = 0x45e514;
 loop { match pc {
 0x45e514 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  cpu.push(0x45e537); f_0045e318(cpu);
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
pub fn f_0045e544(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45e544); }
 let mut pc: u32 = 0x45e544;
 loop { match pc {
 0x45e544 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x45e554); f_0045e160(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45e570; continue; }
  pc = 0x45e558; continue;
 }
 0x45e558 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x45e566; continue; }
  pc = 0x45e55c; continue;
 }
 0x45e55c => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x45e57c; continue;
 }
 0x45e566 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.and32(cpu.eax, 0xffu32); cpu.eax = v; }
  if !cpu.zf { pc = 0x45e57c; continue; }
  pc = 0x45e570; continue;
 }
 0x45e570 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45e57c => {
  { cpu.and32(cpu.eax, 0x80u32); }
  if cpu.zf { pc = 0x45e594; continue; }
  pc = 0x45e584; continue;
 }
 0x45e584 => {
  { cpu.sub32(cpu.eax, 0x80u32); }
  if cpu.zf { pc = 0x45e594; continue; }
  pc = 0x45e58c; continue;
 }
 0x45e58c => {
  { cpu.sub32(cpu.eax, 0x90u32); }
  if !cpu.zf { pc = 0x45e5a3; continue; }
  pc = 0x45e594; continue;
 }
 0x45e594 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45e5a3 => {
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
pub fn f_0045e5c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45e5c0); }
 let mut pc: u32 = 0x45e5c0;
 loop { match pc {
 0x45e5c0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { cpu.sub32(cpu.ebx, 0x0u32); }
  if (cpu.sf != cpu.of) { pc = 0x45e5d3; continue; }
  pc = 0x45e5ce; continue;
 }
 0x45e5ce => {
  { cpu.sub32(cpu.ebx, 0x1du32); }
  if (cpu.sf != cpu.of) { pc = 0x45e615; continue; }
  pc = 0x45e5d3; continue;
 }
 0x45e5d3 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47e7ebu32; cpu.edx = v; }
  { let v = 0xdu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47e7d0u32; cpu.push(v); }
  cpu.push(0x45e5e8); f_00442884(cpu);
  { let v: u32 = 0x47e7ebu32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0xdu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47e7feu32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x45e603); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45e615); f_0043e9ec(cpu);
  pc = 0x45e615; continue;
 }
 0x45e615 => {
  { let v: u32 = cpu.esi; cpu.w32(0x5c8c10u32.wrapping_add(cpu.ebx.wrapping_mul(4)), v); }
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
pub fn f_0045e628(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45e628); }
 let mut pc: u32 = 0x45e628;
 loop { match pc {
 0x45e628 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x0u32); }
  if (cpu.sf != cpu.of) { pc = 0x45e639; continue; }
  pc = 0x45e634; continue;
 }
 0x45e634 => {
  { cpu.sub32(cpu.ebx, 0x1du32); }
  if (cpu.sf != cpu.of) { pc = 0x45e67b; continue; }
  pc = 0x45e639; continue;
 }
 0x45e639 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47e7ebu32; cpu.edx = v; }
  { let v = 0x15u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47e7d0u32; cpu.push(v); }
  cpu.push(0x45e64e); f_00442884(cpu);
  { let v: u32 = 0x47e7ebu32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x15u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47e7feu32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x45e669); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45e67b); f_0043e9ec(cpu);
  pc = 0x45e67b; continue;
 }
 0x45e67b => {
  { let v: u32 = cpu.r32(0x5c8c10u32.wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.eax = v; }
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
pub fn f_0045e690(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45e690); }
 let mut pc: u32 = 0x45e690;
 loop { match pc {
 0x45e690 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { cpu.sub32(cpu.ecx, 0x0u32); }
  if (cpu.sf != cpu.of) { pc = 0x45e6f1; continue; }
  pc = 0x45e6a5; continue;
 }
 0x45e6a5 => {
  { cpu.sub32(cpu.ecx, 0x39u32); }
  if (cpu.sf == cpu.of) { pc = 0x45e6f1; continue; }
  pc = 0x45e6ae; continue;
 }
 0x45e6ae => {
  { let v: u32 = 0xfffffff9u32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (cpu.cf || cpu.zf) { pc = 0x45e6da; continue; }
  pc = 0x45e6b6; continue;
 }
 0x45e6b6 => {
  { let v: u32 = 0xffffffdau32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.cf || cpu.zf) { pc = 0x45e6da; continue; }
  pc = 0x45e6be; continue;
 }
 0x45e6be => {
  { let v: u32 = cpu.ebx; cpu.w32(0x5c8c94u32.wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { cpu.sub32(cpu.ecx, 0x36u32); }
  if !cpu.zf { pc = 0x45e6d0; continue; }
  pc = 0x45e6ca; continue;
 }
 0x45e6ca => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x5c8c90u32, v); }
  pc = 0x45e6d0; continue;
 }
 0x45e6d0 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45e6da => {
  { let v: u32 = 0x47e92cu32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x45e6ec); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  cpu.poll(); pc = 0x45e6be; continue;
 }
 0x45e6f1 => {
  { let v: u32 = 0x47e904u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x45e703); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  cpu.poll(); pc = 0x45e6ae; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045e708(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45e708); }
 let mut pc: u32 = 0x45e708;
 loop { match pc {
 0x45e708 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x0u32); }
  if (cpu.sf != cpu.of) { pc = 0x45e7a7; continue; }
  pc = 0x45e719; continue;
 }
 0x45e719 => {
  { cpu.sub32(cpu.ecx, 0x39u32); }
  if (cpu.sf == cpu.of) { pc = 0x45e7a7; continue; }
  pc = 0x45e722; continue;
 }
 0x45e722 => {
  { let v: u32 = 0xfffffff9u32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x3u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x45e756; continue; }
  pc = 0x45e72a; continue;
 }
 0x45e72a => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45e789; continue; }
  pc = 0x45e732; continue;
 }
 0x45e732 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x45e77b; continue; }
  pc = 0x45e737; continue;
 }
 0x45e737 => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if cpu.zf { pc = 0x45e76d; continue; }
  pc = 0x45e73c; continue;
 }
 0x45e73c => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  cpu.push(0x45e743); f_004420fc(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.eax = v; }
  { let v: u8 = (!cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45e756 => {
  { let v: u32 = 0xffffffd9u32; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.ecx); cpu.eax = v; }
  if !cpu.zf { pc = 0x45e797; continue; }
  pc = 0x45e75f; continue;
 }
 0x45e75f => {
  { let v: u32 = cpu.r32(0x5bb874u32); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45e76d => {
  { let v: u32 = cpu.r32(0x5b982cu32); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45e77b => {
  cpu.push(0x45e780); f_00450214(cpu);
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45e789 => {
  cpu.push(0x45e78e); f_00450228(cpu);
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45e797 => {
  { let v: u32 = cpu.r32(0x5c8c94u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45e7a7 => {
  { let v: u32 = 0x47e951u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x45e7b9); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  cpu.poll(); pc = 0x45e722; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045e7c4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45e7c4); }
 let mut pc: u32 = 0x45e7c4;
 loop { match pc {
 0x45e7c4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = 0x5c8c94u32; cpu.esi = v; }
  { let v: u32 = 0xe4u32; cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x45e7e6; continue; }
  pc = 0x45e7e4; continue;
 }
 0x45e7e4 => {
  { cpu.movs(1, true); }
  pc = 0x45e7e6; continue;
 }
 0x45e7e6 => {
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
pub fn f_0045e7f4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45e7f4); }
 let mut pc: u32 = 0x45e7f4;
 loop { match pc {
 0x45e7f4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x5c8c94u32; cpu.edi = v; }
  { let v: u32 = 0xe4u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x45e816; continue; }
  pc = 0x45e814; continue;
 }
 0x45e814 => {
  { cpu.movs(1, true); }
  pc = 0x45e816; continue;
 }
 0x45e816 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = 0x36u32; cpu.eax = v; }
  cpu.push(0x45e821); f_0045e708(cpu);
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x5c8c90u32, v); }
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
pub fn f_0045e834(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45e834); }
 let mut pc: u32 = 0x45e834;
 loop { match pc {
 0x45e834 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x5c8c94u32; cpu.edi = v; }
  { let v: u32 = 0x47e820u32; cpu.esi = v; }
  { let v: u32 = 0xe4u32; cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x45e859; continue; }
  pc = 0x45e857; continue;
 }
 0x45e857 => {
  { cpu.movs(1, true); }
  pc = 0x45e859; continue;
 }
 0x45e859 => {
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
pub fn f_0045e870(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45e870); }
 let mut pc: u32 = 0x45e870;
 loop { match pc {
 0x45e870 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8de0u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x47e980u32, v); }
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
pub fn f_0045e890(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45e890); }
 let mut pc: u32 = 0x45e890;
 loop { match pc {
 0x45e890 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x45e8a0; continue; }
  pc = 0x45e89b; continue;
 }
 0x45e89b => {
  cpu.push(0x45e8a0); f_0045e870(cpu);
  pc = 0x45e8a0; continue;
 }
 0x45e8a0 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x5c8de0u32, v); }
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
pub fn f_0045e8b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45e8b0); }
 let mut pc: u32 = 0x45e8b0;
 loop { match pc {
 0x45e8b0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x5c8de0u32); cpu.eax = v; }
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
pub fn f_0045e8c4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45e8c4); }
 let mut pc: u32 = 0x45e8c4;
 loop { match pc {
 0x45e8c4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0xffffffffu32); }
  if cpu.zf { pc = 0x45e8d5; continue; }
  pc = 0x45e8d0; continue;
 }
 0x45e8d0 => {
  cpu.push(0x45e8d5); f_0045e870(cpu);
  pc = 0x45e8d5; continue;
 }
 0x45e8d5 => {
  { let v: u32 = cpu.ebx; cpu.w32(0x47e980u32, v); }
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
pub fn f_0045e8e8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45e8e8); }
 let mut pc: u32 = 0x45e8e8;
 loop { match pc {
 0x45e8e8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x47e980u32); cpu.eax = v; }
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
pub fn f_0045e8fc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45e8fc); }
 let mut pc: u32 = 0x45e8fc;
 loop { match pc {
 0x45e8fc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  cpu.push(0x45e910); f_0045f718(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x45ea9e; continue; }
  pc = 0x45e91a; continue;
 }
 0x45e91a => {
  cpu.push(0x45e91f); f_0045e8b0(cpu);
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if !cpu.zf { pc = 0x45e9ad; continue; }
  pc = 0x45e927; continue;
 }
 0x45e927 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x45e92e); f_0045f5c8(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45e936; continue; }
  pc = 0x45e932; continue;
 }
 0x45e932 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  pc = 0x45e940; continue;
 }
 0x45e936 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45e9ad; continue; }
  pc = 0x45e940; continue;
 }
 0x45e940 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45ea7c; continue; }
  pc = 0x45e948; continue;
 }
 0x45e948 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x45e95f); f_0045f764(cpu);
  { let v: u32 = cpu.r32(0x5c8d80u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if !cpu.zf { pc = 0x45e97e; continue; }
  pc = 0x45e96c; continue;
 }
 0x45e96c => {
  { let v: u32 = cpu.r32(0x5c8d84u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  if cpu.zf { pc = 0x45ea7c; continue; }
  pc = 0x45e97c; continue;
 }
 0x45e97c => {
  pc = 0x45e986; continue;
 }
 0x45e97e => {
  { let v: u32 = cpu.r32(0x5c8d84u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  pc = 0x45e986; continue;
 }
 0x45e986 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.ecx); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x45e997); f_00454330(cpu);
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8d80u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x5c8d84u32, v); }
  pc = 0x45ea7c; continue;
 }
 0x45e9ad => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x45e9b4); f_0045e890(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45e9cb; continue; }
  pc = 0x45e9ba; continue;
 }
 0x45e9ba => {
  { let v: u32 = 0x8u32; cpu.eax = v; }
  cpu.push(0x45e9c4); f_0044cf90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  cpu.push(0x45e9cb); f_004540fc(cpu);
  pc = 0x45e9cb; continue;
 }
 0x45e9cb => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x45e9d2); f_0045f5c8(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45e9e1; continue; }
  pc = 0x45e9d6; continue;
 }
 0x45e9d6 => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x45ea7c; continue;
 }
 0x45e9e1 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x5c8d80u32; cpu.edx = v; }
  { let v: u32 = 0x5c8d84u32; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x45e9fc); f_0045f764(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x45ea03); f_0045f3dc(cpu);
  { let v: u32 = 0x5c8da0u32; cpu.edx = v; }
  { let v: u32 = 0x40u32; cpu.ecx = v; }
  cpu.push(0x45ea12); f_0045e4e8(cpu);
  cpu.push(0x45ea17); f_0044eea8(cpu);
  { let v: u32 = 0x8u32; cpu.eax = v; }
  cpu.push(0x45ea21); f_0044cf90(cpu);
  { let v: u32 = cpu.r32(0x5c8d84u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0xfffffffcu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5c8d80u32); cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x45ea3a); f_0044fa30(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xffffffecu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x5c8da0u32; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  cpu.push(0x45ea6a); f_0045f990(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45ea8d; continue; }
  pc = 0x45ea70; continue;
 }
 0x45ea70 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x3e3u32; cpu.edx = v; }
  cpu.push(0x45ea7c); f_004545b0(cpu);
  pc = 0x45ea7c; continue;
 }
 0x45ea7c => {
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
 0x45ea8d => {
  { let v: u32 = 0x47e988u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45ea9c); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x45ea70; continue;
 }
 0x45ea9e => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  cpu.push(0x45eaa5); f_0045e890(cpu);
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
pub fn f_0045eab4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45eab4); }
 let mut pc: u32 = 0x45eab4;
 loop { match pc {
 0x45eab4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x45eac8; continue;
 }
 0x45eac8 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x45eacf); f_0045a7bc(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if cpu.zf { pc = 0x45ee34; continue; }
  pc = 0x45eada; continue;
 }
 0x45eada => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x45eae1); f_0042c2b8(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45ee34; continue; }
  pc = 0x45eae9; continue;
 }
 0x45eae9 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x45eaf0); f_0042c3a4(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45eb32; continue; }
  pc = 0x45eaf4; continue;
 }
 0x45eaf4 => {
  cpu.push(0x45eaf9); f_0045e8e8(cpu);
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.zf { pc = 0x45eb21; continue; }
  pc = 0x45eafd; continue;
 }
 0x45eafd => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45eb1a; continue; }
  pc = 0x45eb03; continue;
 }
 0x45eb03 => {
  { let v: u32 = 0x8u32; cpu.eax = v; }
  cpu.push(0x45eb0d); f_0044cf90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  cpu.push(0x45eb14); f_004540fc(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x45eb1a; continue;
 }
 0x45eb1a => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x45eb21); f_0045e8c4(cpu);
  pc = 0x45eb21; continue;
 }
 0x45eb21 => {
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
 0x45eb32 => {
  cpu.push(0x45eb37); f_0045e8e8(cpu);
  { cpu.sub32(cpu.esi, cpu.eax); }
  if !cpu.zf { pc = 0x45eb3f; continue; }
  pc = 0x45eb3b; continue;
 }
 0x45eb3b => {
  { let v: u8 = (cpu.eax as u8) ^ (cpu.eax as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x45eb41; continue;
 }
 0x45eb3f => {
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x45eb41; continue;
 }
 0x45eb41 => {
  { cpu.sub8((cpu.eax as u8), 0x1u8); }
  if cpu.zf { pc = 0x45ec28; continue; }
  pc = 0x45eb4a; continue;
 }
 0x45eb4a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45ee23; continue; }
  pc = 0x45eb54; continue;
 }
 0x45eb54 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x45eb5b); f_0042c3e4(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45ebc7; continue; }
  pc = 0x45eb63; continue;
 }
 0x45eb63 => {
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x45eb73); f_0044cc10(cpu);
  { let v: u32 = cpu.r32(0x5c8d88u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if !cpu.zf { pc = 0x45eb96; continue; }
  pc = 0x45eb80; continue;
 }
 0x45eb80 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x5c8d8cu32); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if cpu.zf { pc = 0x45ee23; continue; }
  pc = 0x45eb94; continue;
 }
 0x45eb94 => {
  pc = 0x45eba2; continue;
 }
 0x45eb96 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x5c8d8cu32); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  pc = 0x45eba2; continue;
 }
 0x45eba2 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edi = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.ecx); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x45ebb1); f_00454330(cpu);
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8d88u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x5c8d8cu32, v); }
  pc = 0x45ee23; continue;
 }
 0x45ebc7 => {
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  cpu.push(0x45ebd4); f_0044e414(cpu);
  { let v: u32 = cpu.r32(0x5c8d94u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if !cpu.zf { pc = 0x45ebf6; continue; }
  pc = 0x45ebe1; continue;
 }
 0x45ebe1 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x5c8d98u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  if cpu.zf { pc = 0x45ee23; continue; }
  pc = 0x45ebf4; continue;
 }
 0x45ebf4 => {
  pc = 0x45ec01; continue;
 }
 0x45ebf6 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x5c8d98u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  pc = 0x45ec01; continue;
 }
 0x45ec01 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edi = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.ecx); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x45ec12); f_00454330(cpu);
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8d94u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x5c8d98u32, v); }
  pc = 0x45ee23; continue;
 }
 0x45ec28 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45ec45; continue; }
  pc = 0x45ec2e; continue;
 }
 0x45ec2e => {
  { let v: u32 = 0x8u32; cpu.eax = v; }
  cpu.push(0x45ec38); f_0044cf90(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  cpu.push(0x45ec3f); f_004540fc(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x45ec45; continue;
 }
 0x45ec45 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x45ec4c); f_0045e8c4(cpu);
  { let v: u32 = 0x5c8d88u32; cpu.edx = v; }
  { let v: u32 = 0x5c8d8cu32; cpu.ecx = v; }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  cpu.push(0x45ec60); f_0044cc10(cpu);
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x45ec67); f_0042c01c(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x5c8d90u32, v); }
  { let v: u32 = 0x5c8da0u32; cpu.edx = v; }
  { let v: u32 = 0x40u32; cpu.ecx = v; }
  cpu.push(0x45ec7b); f_0045e4e8(cpu);
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x45ec82); f_0042c3e4(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45ed04; continue; }
  pc = 0x45ec8a; continue;
 }
 0x45ec8a => {
  cpu.push(0x45ec8f); f_0044eea8(cpu);
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x45ec9c); f_0042c0bc(cpu);
  { let v: u32 = 0x8u32; cpu.eax = v; }
  cpu.push(0x45eca6); f_0044cf90(cpu);
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5c8d88u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ecx); cpu.edx = v; }
  { let v: u32 = 0xfffffffcu32; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x5c8d8cu32); cpu.edx = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.edx); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.edx); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  cpu.push(0x45eccd); f_0044fa30(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xffffffecu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x5c8da0u32; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  cpu.push(0x45ecfd); f_0045f990(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x45ed90; continue;
 }
 0x45ed04 => {
  { cpu.sub8(cpu.r8(0x5c8da0u32), 0x20u8); }
  if (cpu.sf == cpu.of) { pc = 0x45ed1e; continue; }
  pc = 0x45ed0d; continue;
 }
 0x45ed0d => {
  { let v: u8 = cpu.r8(0x5c8da1u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x45ed1e; continue; }
  pc = 0x45ed17; continue;
 }
 0x45ed17 => {
  cpu.push(0x45ed1c); f_0044ee7c(cpu);
  pc = 0x45ed23; continue;
 }
 0x45ed1e => {
  cpu.push(0x45ed23); f_0044eea8(cpu);
  pc = 0x45ed23; continue;
 }
 0x45ed23 => {
  cpu.push(0x45ed28); f_0045c584(cpu);
  cpu.push(0x45ed2d); f_0045c664(cpu);
  { let v: u32 = 0x5c8d94u32; cpu.eax = v; }
  { let v: u32 = 0x5c8d98u32; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  cpu.push(0x45ed3e); f_0044e414(cpu);
  { let v: u32 = 0x8u32; cpu.eax = v; }
  cpu.push(0x45ed48); f_0044cf90(cpu);
  { let v: u32 = cpu.r32(0x5c8d98u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x5c8d94u32); cpu.esi = v; }
  cpu.push(0x45ed5e); f_0044fa30(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xffffffecu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x5c8da0u32; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  cpu.push(0x45ed8e); f_0045f990(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x45ed90; continue;
 }
 0x45ed90 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45ee59; continue; }
  pc = 0x45ed9a; continue;
 }
 0x45ed9a => {
  { let v: u32 = 0x3e3u32; cpu.edx = v; }
  cpu.push(0x45eda4); f_004545b0(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c8d88u32); cpu.ebx = v; }
  cpu.push(0x45edb1); f_004547b8(cpu);
  { let v: u32 = 0x2u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(1)); cpu.ebx = v; }
  cpu.push(0x45edba); f_0044da5c(cpu);
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x45edd2; continue; }
  pc = 0x45edbe; continue;
 }
 0x45edbe => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  cpu.push(0x45edc5); f_0044da5c(cpu);
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ebx); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  cpu.push(0x45edd2); f_00454330(cpu);
  pc = 0x45edd2; continue;
 }
 0x45edd2 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c8d88u32); cpu.ebx = v; }
  cpu.push(0x45eddf); f_00454720(cpu);
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(1)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x0u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x45edf7; continue; }
  pc = 0x45ede8; continue;
 }
 0x45ede8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  cpu.push(0x45edf7); f_00454330(cpu);
  pc = 0x45edf7; continue;
 }
 0x45edf7 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c8d8cu32); cpu.ebx = v; }
  cpu.push(0x45ee04); f_004548ec(cpu);
  { let v: u32 = cpu.ebx.wrapping_add(cpu.eax); cpu.ebx = v; }
  cpu.push(0x45ee0b); f_0044da90(cpu);
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x45ee23; continue; }
  pc = 0x45ee0f; continue;
 }
 0x45ee0f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  cpu.push(0x45ee16); f_0044da90(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x45ee23); f_00454330(cpu);
  pc = 0x45ee23; continue;
 }
 0x45ee23 => {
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
 0x45ee34 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x100u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x45eac8; continue; }
  pc = 0x45ee41; continue;
 }
 0x45ee41 => {
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
  cpu.push(0x45ee4b); f_0045e8c4(cpu);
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
 0x45ee59 => {
  { let v: u32 = 0x47e9acu32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45ee68); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  cpu.poll(); pc = 0x45ed9a; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045ee70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45ee70); }
 let mut pc: u32 = 0x45ee70;
 loop { match pc {
 0x45ee70 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8d9cu32, v); }
  cpu.push(0x45ee82); f_0045e870(cpu);
  cpu.push(0x45ee87); f_0044eea8(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x45ee8c; continue;
 }
 0x45ee8c => {
  { let v: u32 = cpu.r32(0x47e984u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45eeee; continue; }
  pc = 0x45ee95; continue;
 }
 0x45ee95 => {
  cpu.push(0x45ee9a); f_0044e270(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45eeee; continue; }
  pc = 0x45ee9e; continue;
 }
 0x45ee9e => {
  { let v: u32 = 0x5c8d9cu32; cpu.eax = v; }
  cpu.push(0x45eea8); f_0045e8fc(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45ef19; continue; }
  pc = 0x45eeb0; continue;
 }
 0x45eeb0 => {
  { let v: u32 = 0x5c8d9cu32; cpu.eax = v; }
  cpu.push(0x45eeba); f_0045eab4(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45ef19; continue; }
  pc = 0x45eec2; continue;
 }
 0x45eec2 => {
  { let v: u32 = cpu.r32(0x5c8d9cu32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45ef19; continue; }
  pc = 0x45eecb; continue;
 }
 0x45eecb => {
  { let v: u32 = 0x8u32; cpu.eax = v; }
  cpu.push(0x45eed5); f_0044cf90(cpu);
  { let v: u32 = cpu.r32(0x5c8d9cu32); cpu.edx = v; }
  cpu.push(0x45eee0); f_004540fc(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8d9cu32, v); }
  cpu.push(0x45eeec); f_0044eea8(cpu);
  pc = 0x45ef19; continue;
 }
 0x45eeee => {
  cpu.push(0x45eef3); f_0045e870(cpu);
  { let v: u32 = cpu.r32(0x5c8d9cu32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45ef19; continue; }
  pc = 0x45eefc; continue;
 }
 0x45eefc => {
  { let v: u32 = 0x8u32; cpu.eax = v; }
  cpu.push(0x45ef06); f_0044cf90(cpu);
  { let v: u32 = cpu.r32(0x5c8d9cu32); cpu.edx = v; }
  cpu.push(0x45ef11); f_004540fc(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8d9cu32, v); }
  pc = 0x45ef19; continue;
 }
 0x45ef19 => {
  cpu.push(0x45ef1e); f_0045c584(cpu);
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x45ef28); f_0045c598(cpu);
  cpu.poll(); pc = 0x45ee8c; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045ef30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45ef30); }
 let mut pc: u32 = 0x45ef30;
 loop { match pc {
 0x45ef30 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c8d9cu32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x47e984u32, v); }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x45ef63; continue; }
  pc = 0x45ef44; continue;
 }
 0x45ef44 => {
  { let v: u32 = 0x8u32; cpu.eax = v; }
  cpu.push(0x45ef4e); f_0044cf90(cpu);
  { let v: u32 = cpu.r32(0x5c8d9cu32); cpu.edx = v; }
  cpu.push(0x45ef59); f_004540fc(cpu);
  { let v: u32 = 0x0u32; cpu.w32(0x5c8d9cu32, v); }
  pc = 0x45ef63; continue;
 }
 0x45ef63 => {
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
pub fn f_0045ef6c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45ef6c); }
 let mut pc: u32 = 0x45ef6c;
 loop { match pc {
 0x45ef6c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x47e984u32, v); }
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
pub fn f_0045ef84(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45ef84); }
 let mut pc: u32 = 0x45ef84;
 loop { match pc {
 0x45ef84 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x47e984u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45efa3; continue; }
  pc = 0x45ef90; continue;
 }
 0x45ef90 => {
  cpu.push(0x45ef95); f_0045ef30(cpu);
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45efa3 => {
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
pub fn f_0045efb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45efb0); }
 let mut pc: u32 = 0x45efb0;
 loop { match pc {
 0x45efb0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8d9cu32, v); }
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
pub fn f_0045efd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45efd0); }
 let mut pc: u32 = 0x45efd0;
 loop { match pc {
 0x45efd0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x5c8df0u32); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x0u32); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x45eff8; continue; }
  pc = 0x45efe4; continue;
 }
 0x45efe4 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x45efe8; continue;
 }
 0x45efe8 => {
  { cpu.sub32(cpu.ecx, cpu.r32(0x5c8df4u32.wrapping_add(cpu.edx))); }
  if cpu.zf { pc = 0x45f014; continue; }
  pc = 0x45eff0; continue;
 }
 0x45eff0 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x1cu32); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x45efe8; continue; }
  pc = 0x45eff8; continue;
 }
 0x45eff8 => {
  { let v: u32 = 0x47e9e0u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x45f007); f_0043e9ec(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45f014 => {
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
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
pub fn f_0045f024(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45f024); }
 let mut pc: u32 = 0x45f024;
 loop { match pc {
 0x45f024 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  cpu.push(0x45f03b); f_0045efd0(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 3u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5c8e04u32.wrapping_add(cpu.edx.wrapping_mul(4))); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x45f0fd; continue; }
  pc = 0x45f053; continue;
 }
 0x45f053 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff0u32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 3u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x5c8e04u32.wrapping_add(cpu.edx.wrapping_mul(4))); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x45f08c); f_004556b8(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45f0ef; continue; }
  pc = 0x45f097; continue;
 }
 0x45f097 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x45adacu32; cpu.edx = v; }
  { let v: u32 = 0x80b0u32; cpu.eax = v; }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = 0x8u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x45f0b3); f_0045c310(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  cpu.push(0x45f0bf); f_004588a0(cpu);
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x45f0e1; continue; }
  pc = 0x45f0c3; continue;
 }
 0x45f0c3 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x45f0ca); f_00458904(cpu);
  { cpu.sub32(cpu.eax, 0x1u32); }
  { let v: u32 = 0x0u32; cpu.eax = v; }
  { let v: u8 = (cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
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
 0x45f0e1 => {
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
 0x45f0ef => {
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
 0x45f0fd => {
  { let v: u32 = 0x47ea16u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x45f10f); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  cpu.poll(); pc = 0x45f053; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045f118(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45f118); }
 let mut pc: u32 = 0x45f118;
 loop { match pc {
 0x45f118 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0xau32); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  if (cpu.sf == cpu.of) { pc = 0x45f210; continue; }
  pc = 0x45f132; continue;
 }
 0x45f132 => {
  { let v: u32 = 0x5c8df4u32; cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x118u32; cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.stos(4, true); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x45f14d; continue; }
  pc = 0x45f14b; continue;
 }
 0x45f14b => {
  { cpu.stos(1, true); }
  pc = 0x45f14d; continue;
 }
 0x45f14d => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x5c8df0u32, v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x45f15b); f_00440f70(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub32(cpu.esi, 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x45f1f0; continue; }
  pc = 0x45f166; continue;
 }
 0x45f166 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 5u32); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 2u32); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x45f178; continue;
 }
 0x45f178 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45f1fc; continue; }
  pc = 0x45f183; continue;
 }
 0x45f183 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8df4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8df8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8dfcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8e00u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8e04u32.wrapping_add(cpu.esi), v); }
  if cpu.zf { pc = 0x45f1e3; continue; }
  pc = 0x45f1b3; continue;
 }
 0x45f1b3 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0xdu32; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x45f1cb); f_0045f024(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x45f1e3); f_0045f024(cpu);
  pc = 0x45f1e3; continue;
 }
 0x45f1e3 => {
  { let v: u32 = cpu.esi.wrapping_add(0x1cu32); cpu.esi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x14u32); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x45f178; continue; }
  pc = 0x45f1f0; continue;
 }
 0x45f1f0 => {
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
 0x45f1fc => {
  { let v: u32 = 0x47ea63u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45f20b); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x45f183; continue;
 }
 0x45f210 => {
  { let v: u32 = 0x47ea35u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45f21f); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x45f132; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045f224(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45f224); }
 let mut pc: u32 = 0x45f224;
 loop { match pc {
 0x45f224 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  cpu.push(0x45f23b); f_0045efd0(cpu);
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 3u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r16(0x5c8dfeu32.wrapping_add(cpu.edx.wrapping_mul(4))) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x5c8dfcu32.wrapping_add(cpu.edx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r16(0x5c8e02u32.wrapping_add(cpu.edx.wrapping_mul(4))) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x5c8e00u32.wrapping_add(cpu.edx.wrapping_mul(4))); cpu.edx = v; }
  { let v: u32 = cpu.edx & 0xffffu32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.cf { pc = 0x45f283; continue; }
  pc = 0x45f27e; continue;
 }
 0x45f27e => {
  { cpu.sub32(cpu.eax, 0x8u32); }
  if (cpu.cf || cpu.zf) { pc = 0x45f2cd; continue; }
  pc = 0x45f283; continue;
 }
 0x45f283 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47eaa2u32; cpu.edx = v; }
  { let v = 0xb8u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47ea87u32; cpu.push(v); }
  cpu.push(0x45f29b); f_00442884(cpu);
  { let v: u32 = 0x47eaa2u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0xb8u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47eab7u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x45f2b9); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45f2cb); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  pc = 0x45f2cd; continue;
 }
 0x45f2cd => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if cpu.cf { pc = 0x45f2da; continue; }
  pc = 0x45f2d5; continue;
 }
 0x45f2d5 => {
  { cpu.sub32(cpu.eax, 0x8u32); }
  if (cpu.cf || cpu.zf) { pc = 0x45f322; continue; }
  pc = 0x45f2da; continue;
 }
 0x45f2da => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47eaa2u32; cpu.edx = v; }
  { let v = 0xb9u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47ea87u32; cpu.push(v); }
  cpu.push(0x45f2f2); f_00442884(cpu);
  { let v: u32 = 0x47eaa2u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0xb9u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47eab7u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x45f310); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45f322); f_0043e9ec(cpu);
  pc = 0x45f322; continue;
 }
 0x45f322 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.cf { pc = 0x45f32e; continue; }
  pc = 0x45f329; continue;
 }
 0x45f329 => {
  { cpu.sub32(cpu.eax, 0x8u32); }
  if (cpu.cf || cpu.zf) { pc = 0x45f378; continue; }
  pc = 0x45f32e; continue;
 }
 0x45f32e => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47eaa2u32; cpu.edx = v; }
  { let v = 0xbau32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47ea87u32; cpu.push(v); }
  cpu.push(0x45f346); f_00442884(cpu);
  { let v: u32 = 0x47eaa2u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0xbau32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47eab7u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x45f364); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45f376); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  pc = 0x45f378; continue;
 }
 0x45f378 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if cpu.cf { pc = 0x45f388; continue; }
  pc = 0x45f383; continue;
 }
 0x45f383 => {
  { cpu.sub32(cpu.eax, 0x8u32); }
  if (cpu.cf || cpu.zf) { pc = 0x45f3d0; continue; }
  pc = 0x45f388; continue;
 }
 0x45f388 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47eaa2u32; cpu.edx = v; }
  { let v = 0xbbu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47ea87u32; cpu.push(v); }
  cpu.push(0x45f3a0); f_00442884(cpu);
  { let v: u32 = 0x47eaa2u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0xbbu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47eab7u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x45f3be); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45f3d0); f_0043e9ec(cpu);
  pc = 0x45f3d0; continue;
 }
 0x45f3d0 => {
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
pub fn f_0045f3dc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45f3dc); }
 let mut pc: u32 = 0x45f3dc;
 loop { match pc {
 0x45f3dc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x45f3e8); f_0045efd0(cpu);
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 3u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5c8e0cu32.wrapping_add(cpu.edx.wrapping_mul(4))); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x45f413; continue; }
  pc = 0x45f3fa; continue;
 }
 0x45f3fa => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c8e0cu32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.edx = v; }
  pc = 0x45f408; continue;
 }
 0x45f408 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45f413 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c8df8u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.edx = v; }
  cpu.poll(); pc = 0x45f408; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045f424(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45f424); }
 let mut pc: u32 = 0x45f424;
 loop { match pc {
 0x45f424 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45f436; continue; }
  pc = 0x45f42f; continue;
 }
 0x45f42f => {
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
  pc = 0x45f43b; continue;
 }
 0x45f436 => {
  cpu.push(0x45f43b); f_0045efd0(cpu);
  pc = 0x45f43b; continue;
 }
 0x45f43b => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x5c8df0u32); cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (cpu.sf == cpu.of) { pc = 0x45f495; continue; }
  pc = 0x45f448; continue;
 }
 0x45f448 => {
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 3u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x5c8df4u32.wrapping_add(cpu.edi.wrapping_mul(4))); cpu.eax = v; }
  cpu.push(0x45f45d); f_00453dac(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x45f46e; continue; }
  pc = 0x45f463; continue;
 }
 0x45f463 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x45f46a); f_00449e20(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45f48b; continue; }
  pc = 0x45f46e; continue;
 }
 0x45f46e => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x45f480; continue; }
  pc = 0x45f472; continue;
 }
 0x45f472 => {
  { let v: u32 = cpu.r32(0x5c8df4u32.wrapping_add(cpu.edi.wrapping_mul(4))); cpu.eax = v; }
  cpu.push(0x45f47e); f_0044b418(cpu);
  pc = 0x45f487; continue;
 }
 0x45f480 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x45f487); f_004529a0(cpu);
  pc = 0x45f487; continue;
 }
 0x45f487 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45f4a3; continue; }
  pc = 0x45f48b; continue;
 }
 0x45f48b => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x5c8df0u32); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x45f448; continue; }
  pc = 0x45f495; continue;
 }
 0x45f495 => {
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
 0x45f4a3 => {
  { let v: u32 = cpu.r32(0x5c8df4u32.wrapping_add(cpu.edi.wrapping_mul(4))); cpu.eax = v; }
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
pub fn f_0045f4b8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45f4b8); }
 let mut pc: u32 = 0x45f4b8;
 loop { match pc {
 0x45f4b8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x45f4c8); f_0045efd0(cpu);
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x45f4ee; continue; }
  pc = 0x45f4cc; continue;
 }
 0x45f4cc => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c8e08u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.edx = v; }
  { let v: u32 = cpu.edx | 0x1u32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5c8e08u32.wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  pc = 0x45f4e4; continue;
 }
 0x45f4e4 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45f4ee => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c8e08u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.edx = v; }
  { let v: u32 = cpu.edx & 0xfffffffeu32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5c8e08u32.wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  cpu.poll(); pc = 0x45f4e4; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045f508(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45f508); }
 let mut pc: u32 = 0x45f508;
 loop { match pc {
 0x45f508 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x45f514); f_0045efd0(cpu);
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c8e08u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1u32; cpu.eax = v; }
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
pub fn f_0045f530(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45f530); }
 let mut pc: u32 = 0x45f530;
 loop { match pc {
 0x45f530 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  cpu.push(0x45f547); f_0045efd0(cpu);
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x45f570; continue; }
  pc = 0x45f54b; continue;
 }
 0x45f54b => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.shl32(cpu.ebx, 3u32); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5c8e08u32.wrapping_add(cpu.edx.wrapping_mul(4))); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x5c8e0cu32.wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.ebx & 0xfffffffdu32; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x5c8e08u32.wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  pc = 0x45f591; continue;
 }
 0x45f570 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5c8e08u32.wrapping_add(cpu.edx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x5c8e0cu32.wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.ecx | 0x2u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x5c8e08u32.wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  pc = 0x45f591; continue;
 }
 0x45f591 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x45f5b2; continue; }
  pc = 0x45f595; continue;
 }
 0x45f595 => {
  { let v: u32 = cpu.r32(0x5c8e08u32.wrapping_add(cpu.edx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax | 0x4u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8e08u32.wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  pc = 0x45f5a6; continue;
 }
 0x45f5a6 => {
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
 0x45f5b2 => {
  { let v: u32 = cpu.r32(0x5c8e08u32.wrapping_add(cpu.edx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xfffffffbu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8e08u32.wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  cpu.poll(); pc = 0x45f5a6; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045f5c8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45f5c8); }
 let mut pc: u32 = 0x45f5c8;
 loop { match pc {
 0x45f5c8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x45f5d4); f_0045efd0(cpu);
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c8e08u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x2u32; cpu.eax = v; }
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
pub fn f_0045f5f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45f5f0); }
 let mut pc: u32 = 0x45f5f0;
 loop { match pc {
 0x45f5f0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x28u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  cpu.push(0x45f60e); f_0044ada8(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x45f6f8; continue; }
  pc = 0x45f618; continue;
 }
 0x45f618 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x45f61f); f_0044aeb4(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x45f6f8; continue; }
  pc = 0x45f62a; continue;
 }
 0x45f62a => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x45f631); f_0044afc4(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x45f6f8; continue; }
  pc = 0x45f63f; continue;
 }
 0x45f63f => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x45f646); f_0044b0d0(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x45f6f8; continue; }
  pc = 0x45f654; continue;
 }
 0x45f654 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  cpu.push(0x45f671); f_0045f224(cpu);
  { let v: u32 = 0x8u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.edi); cpu.ebx = v; }
  { let v: u32 = cpu.imul2_32(cpu.edx, cpu.ebx); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, 3u32); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.ebx, cpu.ecx); cpu.ebx = v; }
  { let v: u32 = cpu.shr32(cpu.ebx, 3u32); cpu.ebx = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.ebx); cpu.edi = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x45f6ea; continue; }
  pc = 0x45f69e; continue;
 }
 0x45f69e => {
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x45f6ea; continue; }
  pc = 0x45f6a6; continue;
 }
 0x45f6a6 => {
  { let v: u32 = 0x8u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.ecx); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.imul2_32(cpu.edx, cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.edx, 3u32); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.esi, cpu.ebx); cpu.esi = v; }
  { let v: u32 = cpu.shr32(cpu.esi, 3u32); cpu.esi = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.esi); cpu.ecx = v; }
  { cpu.sub32(cpu.edi, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x45f6dc; continue; }
  pc = 0x45f6d5; continue;
 }
 0x45f6d5 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x45f706; continue; }
  pc = 0x45f6dc; continue;
 }
 0x45f6dc => {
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
 0x45f6ea => {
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
 0x45f6f8 => {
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
 0x45f706 => {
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
pub fn f_0045f718(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45f718); }
 let mut pc: u32 = 0x45f718;
 loop { match pc {
 0x45f718 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5c8df0u32); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x45f747; continue; }
  pc = 0x45f72a; continue;
 }
 0x45f72a => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x5c8e08u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { cpu.and32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x45f753; continue; }
  pc = 0x45f742; continue;
 }
 0x45f742 => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x45f72a; continue; }
  pc = 0x45f747; continue;
 }
 0x45f747 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45f753 => {
  { let v: u32 = cpu.r32(0x5c8df4u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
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
pub fn f_0045f764(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45f764); }
 let mut pc: u32 = 0x45f764;
 loop { match pc {
 0x45f764 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x20u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ebx = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x45f793); f_0045f224(cpu);
  { let v: u32 = cpu.edi; cpu.eax = v; }
  cpu.push(0x45f79a); f_0044afc4(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  cpu.push(0x45f7a3); f_0044b0d0(cpu);
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 3u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.esi); cpu.ecx = v; }
  { cpu.sub32(cpu.edx, 0x1u32); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x45f7dc; continue; }
  pc = 0x45f7bf; continue;
 }
 0x45f7bf => {
  { cpu.sub32(cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)), 0x8u32); }
  if !cpu.zf { pc = 0x45f7dc; continue; }
  pc = 0x45f7c5; continue;
 }
 0x45f7c5 => {
  { let v: u32 = cpu.add32(cpu.eax, 0x80000000u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.adc32(cpu.eax, 0x80000000u32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x45f7dc; continue;
 }
 0x45f7dc => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  cpu.push(0x45f7e3); f_0044aeb4(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  cpu.push(0x45f7ec); f_0044ada8(cpu);
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x80000000u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.adc32(cpu.eax, 0x80000000u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x45f81d; continue; }
  pc = 0x45f811; continue;
 }
 0x45f811 => {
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
 0x45f81d => {
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x45f82d); f_0044cc10(cpu);
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.edx); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  cpu.poll(); pc = 0x45f811; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045f848(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45f848); }
 let mut pc: u32 = 0x45f848;
 loop { match pc {
 0x45f848 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x5c8df0u32); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x45f877; continue; }
  pc = 0x45f858; continue;
 }
 0x45f858 => {
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 5u32); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 2u32); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.edx); cpu.ebx = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x45f866; continue;
 }
 0x45f866 => {
  { let v: u32 = cpu.r32(0x5c8df4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x1cu32); cpu.edx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if cpu.zf { pc = 0x45f883; continue; }
  pc = 0x45f873; continue;
 }
 0x45f873 => {
  { cpu.sub32(cpu.edx, cpu.ebx); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x45f866; continue; }
  pc = 0x45f877; continue;
 }
 0x45f877 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45f883 => {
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
pub fn f_0045f8a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45f8a0); }
 let mut pc: u32 = 0x45f8a0;
 loop { match pc {
 0x45f8a0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)) as i8 as i32 as u32; cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x45f8bb; continue; }
  pc = 0x45f8b4; continue;
 }
 0x45f8b4 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  pc = 0x45f925; continue;
 }
 0x45f8bb => {
  { cpu.sub32(cpu.edx, 0xau32); }
  if cpu.zf { pc = 0x45f923; continue; }
  pc = 0x45f8c4; continue;
 }
 0x45f8c4 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c8bf8u32); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x45f8f3; continue; }
  pc = 0x45f8d6; continue;
 }
 0x45f8d6 => {
  { cpu.and32(cpu.eax, 0x80u32); }
  if cpu.zf { pc = 0x45f8f3; continue; }
  pc = 0x45f8de; continue;
 }
 0x45f8de => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.ebx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0xffffff7fu32; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 24u32); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 24u32); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  pc = 0x45f8f3; continue;
 }
 0x45f8f3 => {
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45f904; continue; }
  pc = 0x45f8fb; continue;
 }
 0x45f8fb => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edi); cpu.eax = v; }
  pc = 0x45f910; continue;
 }
 0x45f904 => {
  cpu.push(0x45f909); f_00440f70(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.eax)) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edi); cpu.eax = v; }
  pc = 0x45f910; continue;
 }
 0x45f910 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.ebx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 24u32); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 24u32); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { cpu.poll(); pc = 0x45f8bb; continue; }
  pc = 0x45f921; continue;
 }
 0x45f921 => {
  pc = 0x45f925; continue;
 }
 0x45f923 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  pc = 0x45f925; continue;
 }
 0x45f925 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.ecx); cpu.eax = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x45f93b; continue; }
  pc = 0x45f92b; continue;
 }
 0x45f92b => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  pc = 0x45f92d; continue;
 }
 0x45f92d => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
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
 0x45f93b => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.poll(); pc = 0x45f92d; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045f940(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45f940); }
 let mut pc: u32 = 0x45f940;
 loop { match pc {
 0x45f940 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x45f973; continue; }
  pc = 0x45f954; continue;
 }
 0x45f954 => {
  { cpu.and32(cpu.eax, 0x2u32); }
  if cpu.zf { pc = 0x45f967; continue; }
  pc = 0x45f95c; continue;
 }
 0x45f95c => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  cpu.push(0x45f965); f_0045f8a0(cpu);
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.eax); cpu.ebx = v; }
  pc = 0x45f967; continue;
 }
 0x45f967 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45f973 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  cpu.push(0x45f97c); f_0045f8a0(cpu);
  { let v: u32 = cpu.add32(cpu.eax, 0x80000000u32); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.eax, 0x80000000u32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.eax); cpu.ebx = v; }
  cpu.poll(); pc = 0x45f967; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045f990(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45f990); }
 let mut pc: u32 = 0x45f990;
 loop { match pc {
 0x45f990 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x38u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  cpu.push(0x45f9b0); f_00440f70(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x45f9fe; continue; }
  pc = 0x45f9b6; continue;
 }
 0x45f9b6 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47eaebu32; cpu.edx = v; }
  { let v = 0xf3u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47ead0u32; cpu.push(v); }
  cpu.push(0x45f9ce); f_00442884(cpu);
  { let v: u32 = 0x47eaebu32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0xf3u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47eafcu32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x45f9ec); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45f9fe); f_0043e9ec(cpu);
  pc = 0x45f9fe; continue;
 }
 0x45f9fe => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = 0x30u32.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x18cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45fa64; continue; }
  pc = 0x45fa13; continue;
 }
 0x45fa13 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47eaebu32; cpu.edx = v; }
  { let v = 0xfcu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47ead0u32; cpu.push(v); }
  cpu.push(0x45fa2b); f_00442884(cpu);
  { let v: u32 = 0x47eaebu32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0xfcu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47eafcu32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x45fa49); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45fa5b); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x15cu32.wrapping_add(cpu.edx)); cpu.eax = v; }
  pc = 0x45fa64; continue;
 }
 0x45fa64 => {
  cpu.push(0x45fa69); f_00440f70(cpu);
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x45fd8b; continue; }
  pc = 0x45fa7f; continue;
 }
 0x45fa7f => {
  { let v: u32 = cpu.edi; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  pc = 0x45fa88; continue;
 }
 0x45fa88 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x45fa9e); f_0045f940(cpu);
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shl32(cpu.edx, 24u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45fd63; continue; }
  pc = 0x45fab3; continue;
 }
 0x45fab3 => {
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  pc = 0x45fab9; continue;
 }
 0x45fab9 => {
  { cpu.sub32(cpu.eax, 0xau32); }
  if cpu.zf { pc = 0x45fd5d; continue; }
  pc = 0x45fac2; continue;
 }
 0x45fac2 => {
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esi & 0xffu32; cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x100u32); }
  if !cpu.cf { pc = 0x45fad9; continue; }
  pc = 0x45fad2; continue;
 }
 0x45fad2 => {
  { let v: u32 = cpu.r32(0x5c8bf8u32); cpu.eax = v; }
  pc = 0x45fb26; continue;
 }
 0x45fad9 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47eaebu32; cpu.edx = v; }
  { let v = 0x110u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47ead0u32; cpu.push(v); }
  cpu.push(0x45faf1); f_00442884(cpu);
  { let v: u32 = 0x47eaebu32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x110u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47eafcu32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x45fb0f); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45fb21); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0x5c8bf8u32); cpu.eax = v; }
  pc = 0x45fb26; continue;
 }
 0x45fb26 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45fb32; continue; }
  pc = 0x45fb2a; continue;
 }
 0x45fb2a => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.edi = v; }
  pc = 0x45fb61; continue;
 }
 0x45fb32 => {
  { cpu.and32(cpu.esi, 0x80u32); }
  if cpu.zf { pc = 0x45fb5b; continue; }
  pc = 0x45fb3a; continue;
 }
 0x45fb3a => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esi & 0xffffff7fu32; cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 8u32); cpu.esi = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.shl32(cpu.eax, 24u32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  pc = 0x45fb5b; continue;
 }
 0x45fb5b => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.edi = v; }
  pc = 0x45fb61; continue;
 }
 0x45fb61 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x45fd25; continue; }
  pc = 0x45fb69; continue;
 }
 0x45fb69 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edx & 0x8u32; cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x18u32); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  { let v: u32 = 0xffffffccu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x45fb91; continue; }
  pc = 0x45fb85; continue;
 }
 0x45fb85 => {
  cpu.push(0x45fb8a); f_00454eec(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x45fb9d; continue;
 }
 0x45fb91 => {
  cpu.push(0x45fb96); f_00454eec(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x45fb9d; continue;
 }
 0x45fb9d => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  cpu.push(0x45fba4); f_00440f70(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x3cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.esi)) as i16 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x30u32.wrapping_add(cpu.ebx), v); }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.edx; cpu.w32(0x34u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x38u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x45fbc5); f_0042e6f0(cpu);
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45fbd8; continue; }
  pc = 0x45fbcc; continue;
 }
 0x45fbcc => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax | 0x100u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.ebx), v); }
  pc = 0x45fbd8; continue;
 }
 0x45fbd8 => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45fc14; continue; }
  pc = 0x45fbdf; continue;
 }
 0x45fbdf => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5bdd44u32); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8f10u32, v); }
  if cpu.zf { pc = 0x45fc0e; continue; }
  pc = 0x45fbf4; continue;
 }
 0x45fbf4 => {
  { let v: u32 = cpu.r32(0x5c8f10u32); cpu.eax = v; }
  { let v: u32 = 0xffffffc0u32; cpu.edx = v; }
  { let v: u32 = cpu.edx & cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.edx, 1u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5c8f10u32, v); }
  pc = 0x45fc0e; continue;
 }
 0x45fc0e => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2cu32.wrapping_add(cpu.ebx), v); }
  pc = 0x45fc14; continue;
 }
 0x45fc14 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  cpu.push(0x45fc2a); f_00454dfc(cpu);
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 16u32); cpu.edx = v; }
  { cpu.and32(cpu.ecx, 0x4u32); }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  if cpu.zf { pc = 0x45fc94; continue; }
  pc = 0x45fc4c; continue;
 }
 0x45fc4c => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47eaebu32; cpu.edx = v; }
  { let v = 0x168u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47ead0u32; cpu.push(v); }
  cpu.push(0x45fc64); f_00442884(cpu);
  { let v: u32 = 0x47eaebu32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x168u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47eafcu32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x45fc82); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45fc94); f_0043e9ec(cpu);
  pc = 0x45fc94; continue;
 }
 0x45fc94 => {
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  cpu.push(0x45fc9e); f_00454bcc(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45fca7; continue; }
  pc = 0x45fca5; continue;
 }
 0x45fca5 => {
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x45fca7; continue;
 }
 0x45fca7 => {
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.esi)) as i16 as i32 as u32; cpu.esi = v; }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x45fcc0; continue; }
  pc = 0x45fcb6; continue;
 }
 0x45fcb6 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  pc = 0x45fd32; continue;
 }
 0x45fcc0 => {
  cpu.push(0x45fcc5); f_0045c584(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45fd11; continue; }
  pc = 0x45fcc9; continue;
 }
 0x45fcc9 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47eaebu32; cpu.edx = v; }
  { let v = 0x179u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47ead0u32; cpu.push(v); }
  cpu.push(0x45fce1); f_00442884(cpu);
  { let v: u32 = 0x47eaebu32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x179u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47eafcu32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x45fcff); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45fd11); f_0043e9ec(cpu);
  pc = 0x45fd11; continue;
 }
 0x45fd11 => {
  cpu.push(0x45fd16); f_0045c584(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  cpu.push(0x45fd1e); f_0045c598(cpu);
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  pc = 0x45fd32; continue;
 }
 0x45fd25 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.ecx); cpu.esi = v; }
  pc = 0x45fd32; continue;
 }
 0x45fd32 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.shl32(cpu.eax, 24u32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x45fab9; continue; }
  pc = 0x45fd55; continue;
 }
 0x45fd55 => {
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  pc = 0x45fd63; continue;
 }
 0x45fd5d => {
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  pc = 0x45fd63; continue;
 }
 0x45fd63 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.ecx); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.edx); cpu.esi = v; }
  { cpu.sub32(cpu.eax, 0xau32); }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x45fd7f; continue; }
  pc = 0x45fd7b; continue;
 }
 0x45fd7b => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x45fd83; continue;
 }
 0x45fd7f => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.ebx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x45fd83; continue;
 }
 0x45fd83 => {
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x45fa88; continue; }
  pc = 0x45fd8b; continue;
 }
 0x45fd8b => {
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045fd9c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45fd9c); }
 let mut pc: u32 = 0x45fd9c;
 loop { match pc {
 0x45fd9c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { let v: u32 = cpu.ebx & 0xffu32; cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  cpu.push(0x45fdb2); f_00440f70(cpu);
  { let v: u32 = cpu.r32(0x5c8bf8u32); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x45fdc4; continue; }
  pc = 0x45fdbc; continue;
 }
 0x45fdbc => {
  { cpu.and32(cpu.ebx, 0x80u32); }
  if !cpu.zf { pc = 0x45fde1; continue; }
  pc = 0x45fdc4; continue;
 }
 0x45fdc4 => {
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45fddd; continue; }
  pc = 0x45fdcc; continue;
 }
 0x45fdcc => {
  { let v: u32 = 0x1u32; cpu.edx = v; }
  pc = 0x45fdd1; continue;
 }
 0x45fdd1 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45fddd => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.poll(); pc = 0x45fdd1; continue;
 }
 0x45fde1 => {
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
pub fn f_0045fdf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45fdf0); }
 let mut pc: u32 = 0x45fdf0;
 loop { match pc {
 0x45fdf0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x5c8f20u32; cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x140u32; cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.stos(4, true); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x45fe12; continue; }
  pc = 0x45fe10; continue;
 }
 0x45fe10 => {
  { cpu.stos(1, true); }
  pc = 0x45fe12; continue;
 }
 0x45fe12 => {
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
pub fn f_0045fe20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45fe20); }
 let mut pc: u32 = 0x45fe20;
 loop { match pc {
 0x45fe20 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0x5c8f20u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x140u32; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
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
pub fn f_0045fe38(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45fe38); }
 let mut pc: u32 = 0x45fe38;
 loop { match pc {
 0x45fe38 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x45fe3f; continue;
 }
 0x45fe3f => {
  { cpu.sub32(cpu.eax, cpu.r32(0x5c8f20u32.wrapping_add(cpu.edx))); }
  if cpu.zf { pc = 0x45fe5b; continue; }
  pc = 0x45fe47; continue;
 }
 0x45fe47 => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x14u32); cpu.edx = v; }
  { cpu.sub32(cpu.ecx, 0x10u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x45fe3f; continue; }
  pc = 0x45fe50; continue;
 }
 0x45fe50 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45fe5b => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = 0x5c8f20u32.wrapping_add(cpu.ecx); cpu.eax = v; }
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
pub fn f_0045fe70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45fe70); }
 let mut pc: u32 = 0x45fe70;
 loop { match pc {
 0x45fe70 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x45fef1; continue; }
  pc = 0x45fe7f; continue;
 }
 0x45fe7f => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x45fe86); f_0045fe38(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45fee0; continue; }
  pc = 0x45fe8e; continue;
 }
 0x45fe8e => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  pc = 0x45fe92; continue;
 }
 0x45fe92 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x5c8f20u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x45fec1; continue; }
  pc = 0x45fea0; continue;
 }
 0x45fea0 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x10u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x45fe92; continue; }
  pc = 0x45fea6; continue;
 }
 0x45fea6 => {
  { let v: u32 = 0x47eb68u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x45feb5); f_0043e9ec(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45fec1 => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x5c8f20u32.wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 2u32); cpu.edx = v; }
  { let v: u32 = 0x5c8f20u32.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45fee0 => {
  { let v: u32 = 0x47eb46u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45feef); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x45fe8e; continue;
 }
 0x45fef1 => {
  { let v: u32 = 0x47eb20u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45ff00); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x45fe7f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045ff08(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45ff08); }
 let mut pc: u32 = 0x45ff08;
 loop { match pc {
 0x45ff08 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x45ff15; continue;
 }
 0x45ff15 => {
  { let v: u32 = cpu.r32(0x5c8f20u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x14u32); cpu.eax = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x45ffa9; continue; }
  pc = 0x45ff26; continue;
 }
 0x45ff26 => {
  { let v: u32 = cpu.r32(0x5c8f10u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5c8f18u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x5c8f1cu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x5c8f10u32.wrapping_add(cpu.eax), v); }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x45ff97; continue; }
  pc = 0x45ff48; continue;
 }
 0x45ff48 => {
  { let v: u32 = cpu.r32(0x5c8f10u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x0u32); }
  if (cpu.sf != cpu.of) { pc = 0x45ff73; continue; }
  pc = 0x45ff53; continue;
 }
 0x45ff53 => {
  { cpu.sub32(cpu.edx, 0x18u32); }
  if !cpu.zf { pc = 0x45ffa9; continue; }
  pc = 0x45ff5c; continue;
 }
 0x45ff5c => {
  { let v: u32 = cpu.r32(0x5c8f14u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x5c8f10u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x5c8f14u32.wrapping_add(cpu.eax), v); }
  pc = 0x45ffa9; continue;
 }
 0x45ff73 => {
  { let v: u32 = cpu.r32(0x5c8f14u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = 0x18u32; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x5c8f10u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x5c8f14u32.wrapping_add(cpu.eax), v); }
  if (cpu.sf == cpu.of) { pc = 0x45ffa9; continue; }
  pc = 0x45ff8d; continue;
 }
 0x45ff8d => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5c8f14u32.wrapping_add(cpu.eax), v); }
  pc = 0x45ffa9; continue;
 }
 0x45ff97 => {
  { cpu.sub32(cpu.r32(0x5c8f10u32.wrapping_add(cpu.eax)), 0x0u32); }
  if (cpu.sf == cpu.of) { pc = 0x45ffa9; continue; }
  pc = 0x45ffa0; continue;
 }
 0x45ffa0 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5c8f10u32.wrapping_add(cpu.eax), v); }
  pc = 0x45ffa9; continue;
 }
 0x45ffa9 => {
  { cpu.sub32(cpu.eax, 0x140u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x45ff15; continue; }
  pc = 0x45ffb5; continue;
 }
 0x45ffb5 => {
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
pub fn f_0045ffc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45ffc0); }
 let mut pc: u32 = 0x45ffc0;
 loop { match pc {
 0x45ffc0 => {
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
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  if cpu.zf { pc = 0x460038; continue; }
  pc = 0x45ffdc; continue;
 }
 0x45ffdc => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x45ffe3); f_0045fe38(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45ffee; continue; }
  pc = 0x45ffe7; continue;
 }
 0x45ffe7 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x45ffee); f_0045fe70(cpu);
  pc = 0x45ffee; continue;
 }
 0x45ffee => {
  { cpu.sub32(cpu.esi, 0x1u32); }
  if cpu.zf { pc = 0x45fffa; continue; }
  pc = 0x45fff3; continue;
 }
 0x45fff3 => {
  { let v: u32 = 0xffffffffu32; cpu.edx = v; }
  pc = 0x45ffff; continue;
 }
 0x45fffa => {
  { let v: u32 = 0x1u32; cpu.edx = v; }
  pc = 0x45ffff; continue;
 }
 0x45ffff => {
  { cpu.sub32(cpu.edi, 0x1u32); }
  { let v: u32 = 0x0u32; cpu.ecx = v; }
  { let v: u8 = (cpu.zf) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.eax), v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x46002b; continue; }
  pc = 0x460014; continue;
 }
 0x460014 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x46001f; continue;
 }
 0x46001f => {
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
 0x46002b => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  cpu.poll(); pc = 0x46001f; continue;
 }
 0x460038 => {
  { let v: u32 = 0x47eb20u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x460047); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x45ffdc; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00460000(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460000); }
 let mut pc: u32 = 0x460000;
 loop { match pc {
 0x460000 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x0u32; cpu.ecx = v; }
  { let v: u8 = (cpu.zf) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.eax), v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x46002b; continue; }
  pc = 0x460014; continue;
 }
 0x460014 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x46001f; continue;
 }
 0x46001f => {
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
 0x46002b => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  cpu.poll(); pc = 0x46001f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00460009(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460009); }
 let mut pc: u32 = 0x460009;
 loop { match pc {
 0x460009 => {
  { let v: u32 = cpu.ror32(cpu.r32(0x48890c50u32.wrapping_add(cpu.ecx)), 16u32); cpu.w32(0x48890c50u32.wrapping_add(cpu.ecx), v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x46002b; continue; }
  pc = 0x460014; continue;
 }
 0x460014 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x46001f; continue;
 }
 0x46001f => {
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
 0x46002b => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  cpu.poll(); pc = 0x46001f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00460011(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460011); }
 let mut pc: u32 = 0x460011;
 loop { match pc {
 0x460011 => {
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  if cpu.zf { pc = 0x46002b; continue; }
  pc = 0x460014; continue;
 }
 0x460014 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  pc = 0x46001f; continue;
 }
 0x46001f => {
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
 0x46002b => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  cpu.poll(); pc = 0x46001f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00460013(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460013); }
 let mut pc: u32 = 0x460013;
 loop { match pc {
 0x460013 => {
  { cpu.pop(); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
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
pub fn f_00460018(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460018); }
 let mut pc: u32 = 0x460018;
 loop { match pc {
 0x460018 => {
  { cpu.df = false; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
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
pub fn f_0046004c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46004c); }
 let mut pc: u32 = 0x46004c;
 loop { match pc {
 0x46004c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x460058); f_0045fe38(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46007b; continue; }
  pc = 0x46005c; continue;
 }
 0x46005c => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x46006f; continue; }
  pc = 0x460063; continue;
 }
 0x460063 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46006f => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46007b => {
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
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
pub fn f_00460090(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460090); }
 let mut pc: u32 = 0x460090;
 loop { match pc {
 0x460090 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  cpu.push(0x46009c); f_0044c418(cpu);
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if cpu.zf { pc = 0x4600a5; continue; }
  pc = 0x4600a0; continue;
 }
 0x4600a0 => {
  { cpu.sub32(cpu.ebx, 0xfffffffeu32); }
  if !cpu.zf { pc = 0x4600c3; continue; }
  pc = 0x4600a5; continue;
 }
 0x4600a5 => {
  { let v: u32 = 0x32u32; cpu.eax = v; }
  cpu.push(0x4600af); f_0045e708(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4600cf; continue; }
  pc = 0x4600b3; continue;
 }
 0x4600b3 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x4600ba); f_00453dac(cpu);
  cpu.push(0x4600bf); f_004529a0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4600cf; continue; }
  pc = 0x4600c3; continue;
 }
 0x4600c3 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4600cf => {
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
pub fn f_004600e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4600e0); }
 let mut pc: u32 = 0x4600e0;
 loop { match pc {
 0x4600e0 => {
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
pub fn f_004600ec(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4600ec); }
 let mut pc: u32 = 0x4600ec;
 loop { match pc {
 0x4600ec => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x46010c); f_0044cc10(cpu);
  { cpu.sub32(cpu.ebx, 0x7u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x4601ca; continue; }
  pc = 0x460115; continue;
 }
 0x460115 => {
  { let v: u32 = cpu.r32(0x47eb80u32.wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.ebx = v; }
  cpu.poll(); pc = cpu.ebx; continue;
 }
 0x4601be => {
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
 0x4601ca => {
  { let v: u32 = 0x47ec18u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x4601d9); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x4601be; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046011e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46011e); }
 let mut pc: u32 = 0x46011e;
 loop { match pc {
 0x46011e => {
  cpu.push(0x460123); f_0044da5c(cpu);
  { let v: u32 = cpu.eax.wrapping_add(0xfffffd80u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x4601be; continue;
 }
 0x4601be => {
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
pub fn f_00460136(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460136); }
 let mut pc: u32 = 0x460136;
 loop { match pc {
 0x460136 => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x4601be; continue;
 }
 0x4601be => {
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
pub fn f_00460147(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460147); }
 let mut pc: u32 = 0x460147;
 loop { match pc {
 0x460147 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x4601be; continue;
 }
 0x4601be => {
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
pub fn f_00460157(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460157); }
 let mut pc: u32 = 0x460157;
 loop { match pc {
 0x460157 => {
  cpu.push(0x46015c); f_0044da5c(cpu);
  { let v: u32 = cpu.eax.wrapping_add(0xfffffd80u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x4601be; continue;
 }
 0x4601be => {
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
pub fn f_0046016e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46016e); }
 let mut pc: u32 = 0x46016e;
 loop { match pc {
 0x46016e => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x4601be; continue;
 }
 0x4601be => {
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
pub fn f_0046017b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46017b); }
 let mut pc: u32 = 0x46017b;
 loop { match pc {
 0x46017b => {
  cpu.push(0x460180); f_0044da5c(cpu);
  { let v: u32 = cpu.eax.wrapping_add(0xfffffd80u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x46018d); f_0044da90(cpu);
  { let v: u32 = cpu.eax.wrapping_add(0xfffffe50u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x4601be; continue;
 }
 0x4601be => {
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
pub fn f_00460197(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460197); }
 let mut pc: u32 = 0x460197;
 loop { match pc {
 0x460197 => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x4601a2); f_0044da90(cpu);
  { let v: u32 = cpu.eax.wrapping_add(0xfffffe50u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x4601be; continue;
 }
 0x4601be => {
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
pub fn f_004601ac(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4601ac); }
 let mut pc: u32 = 0x4601ac;
 loop { match pc {
 0x4601ac => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  cpu.push(0x4601b6); f_0044da90(cpu);
  { let v: u32 = cpu.eax.wrapping_add(0xfffffe50u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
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
pub fn f_004601dc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4601dc); }
 let mut pc: u32 = 0x4601dc;
 loop { match pc {
 0x4601dc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  cpu.push(0x4601f3); f_00454720(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.eax, 0x0u32); }
  if (cpu.sf == cpu.of) { pc = 0x460212; continue; }
  pc = 0x4601fb; continue;
 }
 0x4601fb => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  cpu.push(0x460209); f_00454330(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x460212; continue;
 }
 0x460212 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x460219); f_004547b8(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.eax, 0x280u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x460243; continue; }
  pc = 0x460224; continue;
 }
 0x460224 => {
  { let v: u32 = 0x280u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  cpu.push(0x460237); f_00454330(cpu);
  { let v: u32 = 0x280u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x460243; continue;
 }
 0x460243 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x46024a); f_00454854(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x0u32); }
  if (cpu.sf == cpu.of) { pc = 0x460264; continue; }
  pc = 0x460251; continue;
 }
 0x460251 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.neg32(cpu.ecx); cpu.ecx = v; }
  cpu.push(0x46025e); f_00454330(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x460264; continue;
 }
 0x460264 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x46026b); f_004548ec(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x1b0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x46028e; continue; }
  pc = 0x460275; continue;
 }
 0x460275 => {
  { let v: u32 = 0x1b0u32; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x460285); f_00454330(cpu);
  { let v: u32 = 0x280u32; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x46028e; continue;
 }
 0x46028e => {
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
pub fn f_0046029c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46029c); }
 let mut pc: u32 = 0x46029c;
 loop { match pc {
 0x46029c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x4602ac); f_00453dac(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4602e7; continue; }
  pc = 0x4602b0; continue;
 }
 0x4602b0 => {
  { cpu.sub32(cpu.ebx, 0x0u32); }
  if (cpu.sf != cpu.of) { pc = 0x4602ba; continue; }
  pc = 0x4602b5; continue;
 }
 0x4602b5 => {
  { cpu.sub32(cpu.ebx, 0xau32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4602d6; continue; }
  pc = 0x4602ba; continue;
 }
 0x4602ba => {
  { let v = 0x114u32; cpu.push(v); }
  { let v = 0x47ec39u32; cpu.push(v); }
  cpu.push(0x4602c9); f_00442884(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4602d6 => {
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  cpu.push(0x4602dd); f_00453d14(cpu);
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4602e7 => {
  { let v = 0x113u32; cpu.push(v); }
  { let v = 0x47ec39u32; cpu.push(v); }
  cpu.push(0x4602f6); f_00442884(cpu);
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
pub fn f_00460304(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460304); }
 let mut pc: u32 = 0x460304;
 loop { match pc {
 0x460304 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x460310); f_00453dac(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x460331; continue; }
  pc = 0x460314; continue;
 }
 0x460314 => {
  { let v = 0x121u32; cpu.push(v); }
  { let v = 0x47ec39u32; cpu.push(v); }
  cpu.push(0x460323); f_00442884(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x460331 => {
  cpu.push(0x460336); f_0044958c(cpu);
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
pub fn f_00460340(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460340); }
 let mut pc: u32 = 0x460340;
 loop { match pc {
 0x460340 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  cpu.push(0x460352); f_0044ad24(cpu);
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
pub fn f_0046035c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46035c); }
 let mut pc: u32 = 0x46035c;
 loop { match pc {
 0x46035c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  cpu.push(0x46036e); f_0044abe0(cpu);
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
pub fn f_00460378(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460378); }
 let mut pc: u32 = 0x460378;
 loop { match pc {
 0x460378 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.ebx = v; }
  cpu.push(0x460394); f_0044be14(cpu);
  { cpu.sub32(cpu.esi, 0x6u32); }
  if !cpu.zf { pc = 0x4603a9; continue; }
  pc = 0x460399; continue;
 }
 0x460399 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  pc = 0x46039c; continue;
 }
 0x46039c => {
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
 0x4603a9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  cpu.poll(); pc = 0x46039c; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004603b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4603b0); }
 let mut pc: u32 = 0x4603b0;
 loop { match pc {
 0x4603b0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x4603bc); f_00432c84(cpu);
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
pub fn f_004603c8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4603c8); }
 let mut pc: u32 = 0x4603c8;
 loop { match pc {
 0x4603c8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x4603d4); f_00431500(cpu);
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
pub fn f_004603e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4603e0); }
 let mut pc: u32 = 0x4603e0;
 loop { match pc {
 0x4603e0 => {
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
pub fn f_004603ec(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4603ec); }
 let mut pc: u32 = 0x4603ec;
 loop { match pc {
 0x4603ec => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.sub32(cpu.eax, 0x8u32); }
  if cpu.zf { pc = 0x46040d; continue; }
  pc = 0x4603f4; continue;
 }
 0x4603f4 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x46040d; continue; }
  pc = 0x4603f9; continue;
 }
 0x4603f9 => {
  { cpu.sub32(cpu.eax, 0x2u32); }
  if cpu.zf { pc = 0x46040d; continue; }
  pc = 0x4603fe; continue;
 }
 0x4603fe => {
  { cpu.sub32(cpu.eax, 0x7u32); }
  if cpu.zf { pc = 0x46040d; continue; }
  pc = 0x460403; continue;
 }
 0x460403 => {
  { cpu.sub32(cpu.eax, 0x4u32); }
  if cpu.zf { pc = 0x46040d; continue; }
  pc = 0x460408; continue;
 }
 0x460408 => {
  { cpu.sub32(cpu.eax, 0x3u32); }
  if !cpu.zf { pc = 0x46041b; continue; }
  pc = 0x46040d; continue;
 }
 0x46040d => {
  cpu.push(0x460412); f_00436650(cpu);
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46041b => {
  { let v = 0x194u32; cpu.push(v); }
  { let v = 0x47ec39u32; cpu.push(v); }
  cpu.push(0x46042a); f_00442884(cpu);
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
pub fn f_00460438(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460438); }
 let mut pc: u32 = 0x460438;
 loop { match pc {
 0x460438 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x460444); f_00431af8(cpu);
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
pub fn f_00460450(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460450); }
 let mut pc: u32 = 0x460450;
 loop { match pc {
 0x460450 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x46045c); f_0044d9f0(cpu);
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
pub fn f_00460468(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460468); }
 let mut pc: u32 = 0x460468;
 loop { match pc {
 0x460468 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x460474; continue; }
  pc = 0x460470; continue;
 }
 0x460470 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x460491; continue; }
  pc = 0x460474; continue;
 }
 0x460474 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.edx = v; }
  { let v: u8 = (cpu.zf) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x33u32; cpu.eax = v; }
  cpu.push(0x460488); f_0045e690(cpu);
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x460491 => {
  { let v = 0x1b5u32; cpu.push(v); }
  { let v = 0x47ec39u32; cpu.push(v); }
  cpu.push(0x4604a0); f_00442884(cpu);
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
pub fn f_004604ac(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4604ac); }
 let mut pc: u32 = 0x4604ac;
 loop { match pc {
 0x4604ac => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x5c9080u32); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x4604d7; continue; }
  pc = 0x4604bb; continue;
 }
 0x4604bb => {
  { let v = 0x1c0u32; cpu.push(v); }
  { let v = 0x47ec39u32; cpu.push(v); }
  cpu.push(0x4604ca); f_00442884(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4604d7 => {
  { let v: u32 = cpu.eax; cpu.w32(0x5c9080u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x5c9084u32, v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x5c9088u32, v); }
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
pub fn f_004604f4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4604f4); }
 let mut pc: u32 = 0x4604f4;
 loop { match pc {
 0x4604f4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x460500); f_0045d548(cpu);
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
pub fn f_0046050c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46050c); }
 let mut pc: u32 = 0x46050c;
 loop { match pc {
 0x46050c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x460518); f_0045de4c(cpu);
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
pub fn f_00460524(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460524); }
 let mut pc: u32 = 0x460524;
 loop { match pc {
 0x460524 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  cpu.push(0x46052c); f_004402f8(cpu);
  pc = 0x46052c; continue;
 }
 0x46052c => {
  cpu.push(0x460531); f_0044004c(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x460546; continue; }
  pc = 0x460535; continue;
 }
 0x460535 => {
  cpu.push(0x46053a); f_0045c584(cpu);
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x460544); f_0045c598(cpu);
  cpu.poll(); pc = 0x46052c; continue;
 }
 0x460546 => {
  cpu.push(0x46054b); f_0045ddf0(cpu);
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
pub fn f_00460554(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460554); }
 let mut pc: u32 = 0x460554;
 loop { match pc {
 0x460554 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x460581; continue; }
  pc = 0x460561; continue;
 }
 0x460561 => {
  cpu.push(0x460566); f_0044f91c(cpu);
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if cpu.zf { pc = 0x460581; continue; }
  pc = 0x46056a; continue;
 }
 0x46056a => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x460571); f_0044b464(cpu);
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x460578); f_00453dac(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x460581; continue; }
  pc = 0x46057c; continue;
 }
 0x46057c => {
  cpu.push(0x460581); f_00452a18(cpu);
  pc = 0x460581; continue;
 }
 0x460581 => {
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
pub fn f_0046058c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46058c); }
 let mut pc: u32 = 0x46058c;
 loop { match pc {
 0x46058c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  if cpu.zf { pc = 0x4605e1; continue; }
  pc = 0x4605a1; continue;
 }
 0x4605a1 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x4605e1; continue; }
  pc = 0x4605a5; continue;
 }
 0x4605a5 => {
  { cpu.sub32(cpu.ebx, cpu.esi); }
  if cpu.zf { pc = 0x4605e1; continue; }
  pc = 0x4605a9; continue;
 }
 0x4605a9 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x4605b6; continue; }
  pc = 0x4605ad; continue;
 }
 0x4605ad => {
  cpu.push(0x4605b2); f_0044f91c(cpu);
  { cpu.sub32(cpu.edi, cpu.eax); }
  if !cpu.zf { pc = 0x4605cb; continue; }
  pc = 0x4605b6; continue;
 }
 0x4605b6 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  cpu.push(0x4605bf); f_00441444(cpu);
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
 0x4605cb => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c907cu32, v); }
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
 0x4605e1 => {
  { let v: u32 = 0x47ec50u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x4605f0); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x4605a9; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004605f4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4605f4); }
 let mut pc: u32 = 0x4605f4;
 loop { match pc {
 0x4605f4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  cpu.push(0x460602); f_0045de94(cpu);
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
pub fn f_0046060c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46060c); }
 let mut pc: u32 = 0x46060c;
 loop { match pc {
 0x46060c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  cpu.push(0x460614); f_00436140(cpu);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x460623; continue; }
  pc = 0x460619; continue;
 }
 0x460619 => {
  cpu.push(0x46061e); f_00436140(cpu);
  { cpu.sub32(cpu.eax, 0x2u32); }
  if !cpu.zf { pc = 0x460628; continue; }
  pc = 0x460623; continue;
 }
 0x460623 => {
  cpu.push(0x460628); f_00436efc(cpu);
  pc = 0x460628; continue;
 }
 0x460628 => {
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
pub fn f_00460634(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460634); }
 let mut pc: u32 = 0x460634;
 loop { match pc {
 0x460634 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  cpu.push(0x46063c); f_00432400(cpu);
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
pub fn f_00460648(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460648); }
 let mut pc: u32 = 0x460648;
 loop { match pc {
 0x460648 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  cpu.push(0x460650); f_00436140(cpu);
  { cpu.sub32(cpu.eax, 0x3u32); }
  if !cpu.zf { pc = 0x46065a; continue; }
  pc = 0x460655; continue;
 }
 0x460655 => {
  cpu.push(0x46065a); f_00436efc(cpu);
  pc = 0x46065a; continue;
 }
 0x46065a => {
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
pub fn f_00460664(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460664); }
 let mut pc: u32 = 0x460664;
 loop { match pc {
 0x460664 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x460670; continue; }
  pc = 0x46066c; continue;
 }
 0x46066c => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x46069a; continue; }
  pc = 0x460670; continue;
 }
 0x460670 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x46068c; continue; }
  pc = 0x460675; continue;
 }
 0x460675 => {
  cpu.push(0x46067a); f_0044e160(cpu);
  cpu.push(0x46067f); f_00436140(cpu);
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x4u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x460691; continue; }
  pc = 0x460685; continue;
 }
 0x460685 => {
  cpu.push(0x46068a); f_00436efc(cpu);
  pc = 0x460691; continue;
 }
 0x46068c => {
  cpu.push(0x460691); f_0044e1bc(cpu);
  pc = 0x460691; continue;
 }
 0x460691 => {
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46069a => {
  { let v = 0x25cu32; cpu.push(v); }
  { let v = 0x47ec39u32; cpu.push(v); }
  cpu.push(0x4606a9); f_00442884(cpu);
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
pub fn f_004606b8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4606b8); }
 let mut pc: u32 = 0x4606b8;
 loop { match pc {
 0x4606b8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.edx, 0xffffffffu32); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  if !cpu.zf { pc = 0x4606d9; continue; }
  pc = 0x4606d1; continue;
 }
 0x4606d1 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x460771; continue; }
  pc = 0x4606d9; continue;
 }
 0x4606d9 => {
  { cpu.sub32(cpu.ebx, 0x3u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x460765; continue; }
  pc = 0x4606e2; continue;
 }
 0x4606e2 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x460709; continue; }
  pc = 0x4606e6; continue;
 }
 0x4606e6 => {
  { cpu.sub32(cpu.ebx, 0x1u32); }
  if cpu.zf { pc = 0x460709; continue; }
  pc = 0x4606eb; continue;
 }
 0x4606eb => {
  { cpu.sub32(cpu.ebx, 0x2u32); }
  if !cpu.zf { pc = 0x460709; continue; }
  pc = 0x4606f0; continue;
 }
 0x4606f0 => {
  cpu.push(0x4606f5); f_00431860(cpu);
  cpu.push(0x4606fa); f_0045c584(cpu);
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x460704); f_0045c598(cpu);
  pc = 0x460765; continue;
 }
 0x460709 => {
  { let v: u32 = 0xbu32; cpu.eax = v; }
  cpu.push(0x460713); f_0045e708(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46071e; continue; }
  pc = 0x460717; continue;
 }
 0x460717 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x46071e); f_00463aac(cpu);
  pc = 0x46071e; continue;
 }
 0x46071e => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x46072b; continue; }
  pc = 0x460722; continue;
 }
 0x460722 => {
  cpu.push(0x460727); f_0044f91c(cpu);
  { cpu.sub32(cpu.esi, cpu.eax); }
  if !cpu.zf { pc = 0x460765; continue; }
  pc = 0x46072b; continue;
 }
 0x46072b => {
  cpu.push(0x460730); f_00431b64(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x460765; continue; }
  pc = 0x460734; continue;
 }
 0x460734 => {
  cpu.push(0x460739); f_00436efc(cpu);
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x460759; continue; }
  pc = 0x46073d; continue;
 }
 0x46073d => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  cpu.push(0x460745); f_0042c464(cpu);
  { cpu.and32(cpu.eax, 0x1000000u32); }
  if !cpu.zf { pc = 0x460751; continue; }
  pc = 0x46074d; continue;
 }
 0x46074d => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x460759; continue;
 }
 0x460751 => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.edi & 0xfeffffffu32; cpu.edi = v; }
  pc = 0x460759; continue;
 }
 0x460759 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  cpu.push(0x460765); f_004317cc(cpu);
  pc = 0x460765; continue;
 }
 0x460765 => {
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
 0x460771 => {
  { let v = 0x279u32; cpu.push(v); }
  { let v = 0x47ec39u32; cpu.push(v); }
  cpu.push(0x460780); f_00442884(cpu);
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
pub fn f_00460790(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460790); }
 let mut pc: u32 = 0x460790;
 loop { match pc {
 0x460790 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x46079c); f_00432e4c(cpu);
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
pub fn f_004607a8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4607a8); }
 let mut pc: u32 = 0x4607a8;
 loop { match pc {
 0x4607a8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x4607b4; continue; }
  pc = 0x4607b0; continue;
 }
 0x4607b0 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4607c6; continue; }
  pc = 0x4607b4; continue;
 }
 0x4607b4 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4607e1; continue; }
  pc = 0x4607b8; continue;
 }
 0x4607b8 => {
  cpu.push(0x4607bd); f_0044e5f8(cpu);
  pc = 0x4607bd; continue;
 }
 0x4607bd => {
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4607c6 => {
  { let v = 0x2b9u32; cpu.push(v); }
  { let v = 0x47ec39u32; cpu.push(v); }
  cpu.push(0x4607d5); f_00442884(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4607e1 => {
  cpu.push(0x4607e6); f_0044e674(cpu);
  cpu.poll(); pc = 0x4607bd; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004607e8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4607e8); }
 let mut pc: u32 = 0x4607e8;
 loop { match pc {
 0x4607e8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.ebx = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  cpu.push(0x460805); f_0044e414(cpu);
  { cpu.sub32(cpu.esi, 0x29u32); }
  if !cpu.zf { pc = 0x46081a; continue; }
  pc = 0x46080a; continue;
 }
 0x46080a => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  pc = 0x46080d; continue;
 }
 0x46080d => {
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
 0x46081a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  cpu.poll(); pc = 0x46080d; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00460820(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460820); }
 let mut pc: u32 = 0x460820;
 loop { match pc {
 0x460820 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffecu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  cpu.push(0x46085e); f_00433360(cpu);
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046086c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46086c); }
 let mut pc: u32 = 0x46086c;
 loop { match pc {
 0x46086c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffecu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  cpu.push(0x4608aa); f_00433474(cpu);
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004608b8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4608b8); }
 let mut pc: u32 = 0x4608b8;
 loop { match pc {
 0x4608b8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x4608d0); f_0045019c(cpu);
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
pub fn f_004608dc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4608dc); }
 let mut pc: u32 = 0x4608dc;
 loop { match pc {
 0x4608dc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x4608ea); f_0044c404(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x4608f1); f_00453d28(cpu);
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
pub fn f_004608fc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4608fc); }
 let mut pc: u32 = 0x4608fc;
 loop { match pc {
 0x4608fc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x460914); f_004495f8(cpu);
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
pub fn f_00460920(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460920); }
 let mut pc: u32 = 0x460920;
 loop { match pc {
 0x460920 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x46092c); f_0044fa58(cpu);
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
pub fn f_00460938(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460938); }
 let mut pc: u32 = 0x460938;
 loop { match pc {
 0x460938 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x460944); f_0044fa70(cpu);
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
pub fn f_00460950(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460950); }
 let mut pc: u32 = 0x460950;
 loop { match pc {
 0x460950 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x46095c); f_004315d8(cpu);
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
pub fn f_00460968(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460968); }
 let mut pc: u32 = 0x460968;
 loop { match pc {
 0x460968 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.eax = v; }
  cpu.push(0x460977); f_00436a6c(cpu);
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
pub fn f_00460980(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460980); }
 let mut pc: u32 = 0x460980;
 loop { match pc {
 0x460980 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x46098c); f_00431b14(cpu);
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
pub fn f_00460998(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460998); }
 let mut pc: u32 = 0x460998;
 loop { match pc {
 0x460998 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.push(0x4609a5); f_00445198(cpu);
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
pub fn f_004609b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4609b0); }
 let mut pc: u32 = 0x4609b0;
 loop { match pc {
 0x4609b0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x4609bc); f_00437760(cpu);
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
pub fn f_004609c8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4609c8); }
 let mut pc: u32 = 0x4609c8;
 loop { match pc {
 0x4609c8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0xffffffffu32); }
  if !cpu.zf { pc = 0x4609db; continue; }
  pc = 0x4609d4; continue;
 }
 0x4609d4 => {
  cpu.push(0x4609d9); f_00460c90(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x4609db; continue;
 }
 0x4609db => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  cpu.push(0x4609e7); f_00436a6c(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4609f7; continue; }
  pc = 0x4609eb; continue;
 }
 0x4609eb => {
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  cpu.push(0x4609f7); f_00436a6c(cpu);
  pc = 0x4609f7; continue;
 }
 0x4609f7 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x4609fe); f_00436584(cpu);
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
pub fn f_00460a08(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460a08); }
 let mut pc: u32 = 0x460a08;
 loop { match pc {
 0x460a08 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x460a14); f_004364a4(cpu);
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.push(0x460a1e); f_004365b0(cpu);
  { let v: u32 = 0x2u32; cpu.eax = v; }
  cpu.push(0x460a28); f_004365b0(cpu);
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
pub fn f_00460a34(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460a34); }
 let mut pc: u32 = 0x460a34;
 loop { match pc {
 0x460a34 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47ec5fu32; cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x460a4b); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x460a5d); f_0043e9ec(cpu);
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
pub fn f_00460a68(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460a68); }
 let mut pc: u32 = 0x460a68;
 loop { match pc {
 0x460a68 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c9078u32, v); }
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
pub fn f_00460a80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460a80); }
 let mut pc: u32 = 0x460a80;
 loop { match pc {
 0x460a80 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x460a8c); f_0044b464(cpu);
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
pub fn f_00460a98(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460a98); }
 let mut pc: u32 = 0x460a98;
 loop { match pc {
 0x460a98 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub32(cpu.edi, 0xffffffffu32); }
  if cpu.zf { pc = 0x460b7a; continue; }
  pc = 0x460aaf; continue;
 }
 0x460aaf => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x460ab6); f_00460090(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x460b6e; continue; }
  pc = 0x460abe; continue;
 }
 0x460abe => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x460ac5); f_00453dac(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x460b50; continue; }
  pc = 0x460acf; continue;
 }
 0x460acf => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x460ad6); f_004529a0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x460b44; continue; }
  pc = 0x460ade; continue;
 }
 0x460ade => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x460ae5); f_004633e0(cpu);
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x460af2); f_0042c1a0(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x460aff); f_0044be14(cpu);
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if !cpu.zf { pc = 0x460b13; continue; }
  pc = 0x460b09; continue;
 }
 0x460b09 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if cpu.zf { pc = 0x460b2f; continue; }
  pc = 0x460b13; continue;
 }
 0x460b13 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x460b20); f_0042c4cc(cpu);
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x460b2d); f_0044a93c(cpu);
  pc = 0x460b38; continue;
 }
 0x460b2f => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  cpu.push(0x460b38); f_00463274(cpu);
  pc = 0x460b38; continue;
 }
 0x460b38 => {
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
 0x460b44 => {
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
 0x460b50 => {
  { let v = 0x3d0u32; cpu.push(v); }
  { let v = 0x47ec39u32; cpu.push(v); }
  cpu.push(0x460b5f); f_00442884(cpu);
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
 0x460b6e => {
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
 0x460b7a => {
  { let v = 0x3c5u32; cpu.push(v); }
  { let v = 0x47ec39u32; cpu.push(v); }
  cpu.push(0x460b89); f_00442884(cpu);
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
pub fn f_00460b98(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460b98); }
 let mut pc: u32 = 0x460b98;
 loop { match pc {
 0x460b98 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  cpu.push(0x460ba2); f_0044f9fc(cpu);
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
pub fn f_00460bac(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460bac); }
 let mut pc: u32 = 0x460bac;
 loop { match pc {
 0x460bac => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x460bb8); f_00444884(cpu);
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
pub fn f_00460bc4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460bc4); }
 let mut pc: u32 = 0x460bc4;
 loop { match pc {
 0x460bc4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  cpu.push(0x460bce); f_0044f9cc(cpu);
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
pub fn f_00460bd8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460bd8); }
 let mut pc: u32 = 0x460bd8;
 loop { match pc {
 0x460bd8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x460be4); f_0044e688(cpu);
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
pub fn f_00460bf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460bf0); }
 let mut pc: u32 = 0x460bf0;
 loop { match pc {
 0x460bf0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x460bfc); f_004334d4(cpu);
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
pub fn f_00460c08(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460c08); }
 let mut pc: u32 = 0x460c08;
 loop { match pc {
 0x460c08 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = 0x34u32; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  cpu.push(0x460c1f); f_0045e690(cpu);
  { let v: u32 = 0x36u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  cpu.push(0x460c2b); f_0045e690(cpu);
  { let v: u32 = 0x35u32; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  cpu.push(0x460c37); f_0045e690(cpu);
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
pub fn f_00460c44(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460c44); }
 let mut pc: u32 = 0x460c44;
 loop { match pc {
 0x460c44 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x460c50); f_0045bdb0(cpu);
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
pub fn f_00460c5c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460c5c); }
 let mut pc: u32 = 0x460c5c;
 loop { match pc {
 0x460c5c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x479eccu32); cpu.eax = v; }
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
pub fn f_00460c70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460c70); }
 let mut pc: u32 = 0x460c70;
 loop { match pc {
 0x460c70 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x460c7c); f_00436034(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u32 = 0x0u32; cpu.eax = v; }
  { let v: u8 = (!cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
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
pub fn f_00460c90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460c90); }
 let mut pc: u32 = 0x460c90;
 loop { match pc {
 0x460c90 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  cpu.push(0x460c98); f_00436428(cpu);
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
pub fn f_00460ca4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460ca4); }
 let mut pc: u32 = 0x460ca4;
 loop { match pc {
 0x460ca4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  cpu.push(0x460cac); f_0043643c(cpu);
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
pub fn f_00460cb8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460cb8); }
 let mut pc: u32 = 0x460cb8;
 loop { match pc {
 0x460cb8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x460cc4); f_0044b2d0(cpu);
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
pub fn f_00460cd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460cd0); }
 let mut pc: u32 = 0x460cd0;
 loop { match pc {
 0x460cd0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x460cdc); f_0042de34(cpu);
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
pub fn f_00460ce8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460ce8); }
 let mut pc: u32 = 0x460ce8;
 loop { match pc {
 0x460ce8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x460cf4); f_0042dec0(cpu);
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
pub fn f_00460d00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460d00); }
 let mut pc: u32 = 0x460d00;
 loop { match pc {
 0x460d00 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x460d0c); f_0042df4c(cpu);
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
pub fn f_00460d18(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460d18); }
 let mut pc: u32 = 0x460d18;
 loop { match pc {
 0x460d18 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x460d24); f_0042dff8(cpu);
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
pub fn f_00460d30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460d30); }
 let mut pc: u32 = 0x460d30;
 loop { match pc {
 0x460d30 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x460d3c); f_0042e084(cpu);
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
pub fn f_00460d48(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460d48); }
 let mut pc: u32 = 0x460d48;
 loop { match pc {
 0x460d48 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x460d65; continue; }
  pc = 0x460d55; continue;
 }
 0x460d55 => {
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if cpu.zf { pc = 0x460da1; continue; }
  pc = 0x460d5a; continue;
 }
 0x460d5a => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x460d61); f_0042c464(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x460d84; continue; }
  pc = 0x460d65; continue;
 }
 0x460d65 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x460d72; continue; }
  pc = 0x460d69; continue;
 }
 0x460d69 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x460d70); f_0042c464(cpu);
  pc = 0x460d74; continue;
 }
 0x460d72 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x460d74; continue;
 }
 0x460d74 => {
  cpu.push(0x460d79); f_0042e110(cpu);
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x460d84 => {
  { let v = 0x4d2u32; cpu.push(v); }
  { let v = 0x47ec39u32; cpu.push(v); }
  cpu.push(0x460d93); f_00442884(cpu);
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
 0x460da1 => {
  { let v = 0x4d1u32; cpu.push(v); }
  { let v = 0x47ec39u32; cpu.push(v); }
  cpu.push(0x460db0); f_00442884(cpu);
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
pub fn f_00460dc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460dc0); }
 let mut pc: u32 = 0x460dc0;
 loop { match pc {
 0x460dc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x460dce); f_004364a4(cpu);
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
pub fn f_00460dd8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460dd8); }
 let mut pc: u32 = 0x460dd8;
 loop { match pc {
 0x460dd8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x460df0); f_0045de94(cpu);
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
pub fn f_00460dfc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460dfc); }
 let mut pc: u32 = 0x460dfc;
 loop { match pc {
 0x460dfc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  cpu.push(0x460e0e); f_004326a8(cpu);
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
pub fn f_00460e18(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460e18); }
 let mut pc: u32 = 0x460e18;
 loop { match pc {
 0x460e18 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  cpu.push(0x460e20); f_0044e240(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x460e29; continue; }
  pc = 0x460e24; continue;
 }
 0x460e24 => {
  cpu.push(0x460e29); f_004625a8(cpu);
  pc = 0x460e29; continue;
 }
 0x460e29 => {
  cpu.push(0x460e2e); f_0044f984(cpu);
  { let v: u32 = 0x18u32; cpu.ecx = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v = cpu.ecx; cpu.div32(v); }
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
pub fn f_00460e40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460e40); }
 let mut pc: u32 = 0x460e40;
 loop { match pc {
 0x460e40 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x460e67; continue; }
  pc = 0x460e48; continue;
 }
 0x460e48 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x460e67; continue; }
  pc = 0x460e4c; continue;
 }
 0x460e4c => {
  { let v = 0x511u32; cpu.push(v); }
  { let v = 0x47ec39u32; cpu.push(v); }
  cpu.push(0x460e5b); f_00442884(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x460e67 => {
  { cpu.sub32(cpu.eax, 0x1u32); }
  { let v: u32 = 0x0u32; cpu.edx = v; }
  { let v: u8 = (cpu.zf) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx; cpu.w32(0x5c9074u32, v); }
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
pub fn f_00460e84(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460e84); }
 let mut pc: u32 = 0x460e84;
 loop { match pc {
 0x460e84 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x460e9e; continue; }
  pc = 0x460e91; continue;
 }
 0x460e91 => {
  cpu.push(0x460e96); f_0044f91c(cpu);
  { cpu.sub32(cpu.esi, cpu.eax); }
  if !cpu.zf { pc = 0x460ee1; continue; }
  pc = 0x460e9e; continue;
 }
 0x460e9e => {
  { cpu.sub32(cpu.ebx, 0x1u32); }
  if cpu.zf { pc = 0x460eb2; continue; }
  pc = 0x460ea3; continue;
 }
 0x460ea3 => {
  { cpu.sub32(cpu.ebx, 0x2u32); }
  if cpu.zf { pc = 0x460eb2; continue; }
  pc = 0x460ea8; continue;
 }
 0x460ea8 => {
  { cpu.sub32(cpu.ebx, 0x4u32); }
  if cpu.zf { pc = 0x460eb2; continue; }
  pc = 0x460ead; continue;
 }
 0x460ead => {
  { cpu.sub32(cpu.ebx, 0x3u32); }
  if !cpu.zf { pc = 0x460ec4; continue; }
  pc = 0x460eb2; continue;
 }
 0x460eb2 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x460eb9); f_00436e38(cpu);
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x460ec4 => {
  { let v = 0x523u32; cpu.push(v); }
  { let v = 0x47ec39u32; cpu.push(v); }
  cpu.push(0x460ed3); f_00442884(cpu);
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
 0x460ee1 => {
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
pub fn f_00460eec(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460eec); }
 let mut pc: u32 = 0x460eec;
 loop { match pc {
 0x460eec => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  cpu.push(0x460efe); f_00437218(cpu);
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
pub fn f_00460f08(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460f08); }
 let mut pc: u32 = 0x460f08;
 loop { match pc {
 0x460f08 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  cpu.push(0x460f14); f_00436428(cpu);
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.zf { pc = 0x460f69; continue; }
  pc = 0x460f1c; continue;
 }
 0x460f1c => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x460f28); f_00435f98(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x460f5a; continue; }
  pc = 0x460f2c; continue;
 }
 0x460f2c => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x2u32; cpu.edx = v; }
  cpu.push(0x460f38); f_00435f98(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x460f4b; continue; }
  pc = 0x460f3c; continue;
 }
 0x460f3c => {
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x460f4b => {
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x460f5a => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x460f69 => {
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
pub fn f_00460f78(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460f78); }
 let mut pc: u32 = 0x460f78;
 loop { match pc {
 0x460f78 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x460f84); f_0045ad54(cpu);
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
pub fn f_00460f90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460f90); }
 let mut pc: u32 = 0x460f90;
 loop { match pc {
 0x460f90 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x460f9c); f_0045aa88(cpu);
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
pub fn f_00460fa8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460fa8); }
 let mut pc: u32 = 0x460fa8;
 loop { match pc {
 0x460fa8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x460fb4); f_0044aaac(cpu);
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
pub fn f_00460fc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460fc0); }
 let mut pc: u32 = 0x460fc0;
 loop { match pc {
 0x460fc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.ebx = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x460fdd); f_0044cc10(cpu);
  { cpu.sub32(cpu.esi, 0x89u32); }
  if !cpu.zf { pc = 0x460ff5; continue; }
  pc = 0x460fe5; continue;
 }
 0x460fe5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  pc = 0x460fe8; continue;
 }
 0x460fe8 => {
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
 0x460ff5 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  cpu.poll(); pc = 0x460fe8; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00460ffc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x460ffc); }
 let mut pc: u32 = 0x460ffc;
 loop { match pc {
 0x460ffc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  cpu.push(0x46100e); f_0044e394(cpu);
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  cpu.push(0x461017); f_0044e25c(cpu);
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
pub fn f_00461024(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x461024); }
 let mut pc: u32 = 0x461024;
 loop { match pc {
 0x461024 => {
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
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  if !cpu.zf { pc = 0x461050; continue; }
  pc = 0x46103c; continue;
 }
 0x46103c => {
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if cpu.zf { pc = 0x46109e; continue; }
  pc = 0x461045; continue;
 }
 0x461045 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x46104c); f_0042c464(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x461080; continue; }
  pc = 0x461050; continue;
 }
 0x461050 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x46105f; continue; }
  pc = 0x461054; continue;
 }
 0x461054 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x46105b); f_0042c464(cpu);
  { let v: u32 = cpu.eax; cpu.edx = v; }
  pc = 0x461061; continue;
 }
 0x46105f => {
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  pc = 0x461061; continue;
 }
 0x461061 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x5u32; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x461074); f_0042e444(cpu);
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
 0x461080 => {
  { let v = 0x58du32; cpu.push(v); }
  { let v = 0x47ec39u32; cpu.push(v); }
  cpu.push(0x46108f); f_00442884(cpu);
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
 0x46109e => {
  { let v = 0x58cu32; cpu.push(v); }
  { let v = 0x47ec39u32; cpu.push(v); }
  cpu.push(0x4610ad); f_00442884(cpu);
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
pub fn f_004610bc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4610bc); }
 let mut pc: u32 = 0x4610bc;
 loop { match pc {
 0x4610bc => {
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
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  if !cpu.zf { pc = 0x4610e8; continue; }
  pc = 0x4610d4; continue;
 }
 0x4610d4 => {
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if cpu.zf { pc = 0x461136; continue; }
  pc = 0x4610dd; continue;
 }
 0x4610dd => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x4610e4); f_0042c464(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x461118; continue; }
  pc = 0x4610e8; continue;
 }
 0x4610e8 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x4610f7; continue; }
  pc = 0x4610ec; continue;
 }
 0x4610ec => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x4610f3); f_0042c464(cpu);
  { let v: u32 = cpu.eax; cpu.edx = v; }
  pc = 0x4610f9; continue;
 }
 0x4610f7 => {
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  pc = 0x4610f9; continue;
 }
 0x4610f9 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x5u32; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x46110c); f_0042e4c4(cpu);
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
 0x461118 => {
  { let v = 0x5a0u32; cpu.push(v); }
  { let v = 0x47ec39u32; cpu.push(v); }
  cpu.push(0x461127); f_00442884(cpu);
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
 0x461136 => {
  { let v = 0x59fu32; cpu.push(v); }
  { let v = 0x47ec39u32; cpu.push(v); }
  cpu.push(0x461145); f_00442884(cpu);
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
pub fn f_00461154(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x461154); }
 let mut pc: u32 = 0x461154;
 loop { match pc {
 0x461154 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  cpu.push(0x461168); f_004413c4(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x461178; continue; }
  pc = 0x46116c; continue;
 }
 0x46116c => {
  cpu.push(0x461171); f_0045bd9c(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.esi = v; }
  pc = 0x461178; continue;
 }
 0x461178 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x461216; continue; }
  pc = 0x461180; continue;
 }
 0x461180 => {
  { let v: u32 = 0x47ec6bu32; cpu.eax = v; }
  cpu.push(0x46118a); f_00442810(cpu);
  cpu.push(0x46118f); f_004300c0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4611a7; continue; }
  pc = 0x461193; continue;
 }
 0x461193 => {
  cpu.push(0x461198); f_0042fdb0(cpu);
  cpu.push(0x46119d); f_0045c584(cpu);
  { let v: u32 = 0x2u32; cpu.edx = v; }
  cpu.push(0x4611a7); f_0045c598(cpu);
  pc = 0x4611a7; continue;
 }
 0x4611a7 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x4611bb); f_0045dc2c(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c9080u32, v); }
  cpu.push(0x4611c7); f_0044e190(cpu);
  cpu.push(0x4611cc); f_0045c584(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46120a; continue; }
  pc = 0x4611d0; continue;
 }
 0x4611d0 => {
  cpu.push(0x4611d5); f_0045c584(cpu);
  cpu.push(0x4611da); f_0045c7b8(cpu);
  { cpu.sub32(cpu.eax, 0xc0u32); }
  if cpu.zf { pc = 0x46120a; continue; }
  pc = 0x4611e2; continue;
 }
 0x4611e2 => {
  cpu.push(0x4611e7); f_0045c584(cpu);
  cpu.push(0x4611ec); f_0045c7b8(cpu);
  { cpu.sub32(cpu.eax, 0x30u32); }
  if cpu.zf { pc = 0x46120a; continue; }
  pc = 0x4611f1; continue;
 }
 0x4611f1 => {
  cpu.push(0x4611f6); f_0045c584(cpu);
  cpu.push(0x4611fb); f_0045c7b8(cpu);
  { cpu.sub32(cpu.eax, 0x50u32); }
  if cpu.zf { pc = 0x46120a; continue; }
  pc = 0x461200; continue;
 }
 0x461200 => {
  cpu.push(0x461205); f_0045c584(cpu);
  cpu.push(0x46120a); f_0045c2c4(cpu);
  pc = 0x46120a; continue;
 }
 0x46120a => {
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
 0x461216 => {
  { let v = 0x5b8u32; cpu.push(v); }
  { let v = 0x47ec39u32; cpu.push(v); }
  cpu.push(0x461225); f_00442884(cpu);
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
pub fn f_00461234(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x461234); }
 let mut pc: u32 = 0x461234;
 loop { match pc {
 0x461234 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0x33u32; cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x461246); f_0045e690(cpu);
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
pub fn f_00461250(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x461250); }
 let mut pc: u32 = 0x461250;
 loop { match pc {
 0x461250 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  cpu.push(0x461273); f_0045caac(cpu);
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
pub fn f_00461280(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x461280); }
 let mut pc: u32 = 0x461280;
 loop { match pc {
 0x461280 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  cpu.push(0x46128a); f_004321e8(cpu);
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
pub fn f_00461294(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x461294); }
 let mut pc: u32 = 0x461294;
 loop { match pc {
 0x461294 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x4612a9); f_0045d600(cpu);
  { cpu.and32(cpu.ebx, 0x10u32); }
  if !cpu.zf { pc = 0x4612ce; continue; }
  pc = 0x4612b1; continue;
 }
 0x4612b1 => {
  { let v: u32 = cpu.sar32(cpu.ebx, 8u32); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ebx & 0xfu32; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x4612c4); f_0045d740(cpu);
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4612ce => {
  { let v: u32 = 0x7u32; cpu.eax = v; }
  { let v: u32 = cpu.eax & cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x4612e0); f_004600ec(cpu);
  cpu.poll(); pc = 0x4612b1; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004612e4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4612e4); }
 let mut pc: u32 = 0x4612e4;
 loop { match pc {
 0x4612e4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x461350; continue; }
  pc = 0x4612f3; continue;
 }
 0x4612f3 => {
  cpu.push(0x4612f8); f_0043774c(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if cpu.zf { pc = 0x461309; continue; }
  pc = 0x4612fe; continue;
 }
 0x4612fe => {
  cpu.push(0x461303); f_00436428(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if !cpu.zf { pc = 0x461323; continue; }
  pc = 0x461309; continue;
 }
 0x461309 => {
  cpu.push(0x46130e); f_0043774c(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if !cpu.zf { pc = 0x461341; continue; }
  pc = 0x461314; continue;
 }
 0x461314 => {
  cpu.push(0x461319); f_00436428(cpu);
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x461323 => {
  { let v = 0x616u32; cpu.push(v); }
  { let v = 0x47ec39u32; cpu.push(v); }
  cpu.push(0x461332); f_00442884(cpu);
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
 0x461341 => {
  cpu.push(0x461346); f_0043774c(cpu);
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x461350 => {
  { let v = 0x60du32; cpu.push(v); }
  { let v = 0x47ec39u32; cpu.push(v); }
  cpu.push(0x46135f); f_00442884(cpu);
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
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00461370(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x461370); }
 let mut pc: u32 = 0x461370;
 loop { match pc {
 0x461370 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x46137c); f_00432e78(cpu);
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
pub fn f_00461388(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x461388); }
 let mut pc: u32 = 0x461388;
 loop { match pc {
 0x461388 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  if cpu.zf { pc = 0x461508; continue; }
  pc = 0x4613a8; continue;
 }
 0x4613a8 => {
  { cpu.sub32(cpu.r32(0x5c907cu32), 0x1u32); }
  if cpu.zf { pc = 0x4614f5; continue; }
  pc = 0x4613b5; continue;
 }
 0x4613b5 => {
  cpu.push(0x4613ba); f_0044dad8(cpu);
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x4613d5; continue; }
  pc = 0x4613be; continue;
 }
 0x4613be => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx & 0xfu32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x47e630u32.wrapping_add(cpu.edx.wrapping_mul(4))); cpu.eax = v; }
  cpu.push(0x4613d0); f_0044cf90(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4613e2; continue;
 }
 0x4613d5 => {
  { let v: u32 = 0x8u32; cpu.eax = v; }
  cpu.push(0x4613df); f_0044cf90(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4613e2; continue;
 }
 0x4613e2 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xfu32); }
  if !cpu.zf { pc = 0x461464; continue; }
  pc = 0x4613ee; continue;
 }
 0x4613ee => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x46141d; continue; }
  pc = 0x4613f6; continue;
 }
 0x4613f6 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x4614be; continue; }
  pc = 0x4613fe; continue;
 }
 0x4613fe => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  cpu.push(0x461406); f_0042c464(cpu);
  { cpu.and32(cpu.eax, 0x1000000u32); }
  if cpu.zf { pc = 0x4614a0; continue; }
  pc = 0x461412; continue;
 }
 0x461412 => {
  { let v: u32 = cpu.eax & 0xfeffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x46144d; continue;
 }
 0x46141d => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x46142c; continue; }
  pc = 0x461421; continue;
 }
 0x461421 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  cpu.push(0x461428); f_0045f848(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x46144a; continue; }
  pc = 0x46142c; continue;
 }
 0x46142c => {
  { let v = 0x656u32; cpu.push(v); }
  { let v = 0x47ec39u32; cpu.push(v); }
  cpu.push(0x46143b); f_00442884(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46144a => {
  { let v: u32 = cpu.edi; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x46144d; continue;
 }
 0x46144d => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x46145a); f_0044ba38(cpu);
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  cpu.push(0x461464); f_0044b9a0(cpu);
  pc = 0x461464; continue;
 }
 0x461464 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, 0x20u32); }
  if cpu.zf { pc = 0x4614d2; continue; }
  pc = 0x461473; continue;
 }
 0x461473 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x461494); f_00459b08(cpu);
  pc = 0x461494; continue;
 }
 0x461494 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4614a0 => {
  { let v = 0x65du32; cpu.push(v); }
  { let v = 0x47ec39u32; cpu.push(v); }
  cpu.push(0x4614af); f_00442884(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4614be => {
  { let v: u32 = 0x47ec77u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x4614cd); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x46144d; continue;
 }
 0x4614d2 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x4614f3); f_00459a1c(cpu);
  cpu.poll(); pc = 0x461494; continue;
 }
 0x4614f5 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c907cu32, v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x461508 => {
  { let v = 0x639u32; cpu.push(v); }
  { let v = 0x47ec39u32; cpu.push(v); }
  cpu.push(0x461517); f_00442884(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00461528(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x461528); }
 let mut pc: u32 = 0x461528;
 loop { match pc {
 0x461528 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  if cpu.zf { pc = 0x461549; continue; }
  pc = 0x46153c; continue;
 }
 0x46153c => {
  cpu.push(0x461541); f_0044f91c(cpu);
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if !cpu.zf { pc = 0x46163e; continue; }
  pc = 0x461549; continue;
 }
 0x461549 => {
  cpu.push(0x46154e); f_0044e214(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x461551; continue;
 }
 0x461551 => {
  cpu.push(0x461556); f_004300c0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46156b; continue; }
  pc = 0x46155a; continue;
 }
 0x46155a => {
  cpu.push(0x46155f); f_0045c584(cpu);
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x461569); f_0045c598(cpu);
  cpu.poll(); pc = 0x461551; continue;
 }
 0x46156b => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  cpu.push(0x461572); f_00440f70(cpu);
  { let v: u32 = cpu.r32(0x5c9080u32); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x461584; continue; }
  pc = 0x46157c; continue;
 }
 0x46157c => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x461584; continue; }
  pc = 0x461580; continue;
 }
 0x461580 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x461589; continue;
 }
 0x461584 => {
  { let v: u32 = 0x1u32; cpu.edx = v; }
  pc = 0x461589; continue;
 }
 0x461589 => {
  cpu.push(0x46158e); f_0042fc70(cpu);
  pc = 0x46158e; continue;
 }
 0x46158e => {
  cpu.push(0x461593); f_0045c584(cpu);
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x46159d); f_0045c598(cpu);
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x4615b1; continue; }
  pc = 0x4615a1; continue;
 }
 0x4615a1 => {
  cpu.push(0x4615a6); f_0044f91c(cpu);
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if cpu.zf { pc = 0x4615b1; continue; }
  pc = 0x4615aa; continue;
 }
 0x4615aa => {
  cpu.push(0x4615af); f_0042fdb0(cpu);
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x4615b1; continue;
 }
 0x4615b1 => {
  cpu.push(0x4615b6); f_004300c0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x46158e; continue; }
  pc = 0x4615ba; continue;
 }
 0x4615ba => {
  { let v: u32 = cpu.r32(0x5c9080u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4615e4; continue; }
  pc = 0x4615c3; continue;
 }
 0x4615c3 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x4615d0; continue; }
  pc = 0x4615cb; continue;
 }
 0x4615cb => {
  cpu.push(0x4615d0); f_0044e1bc(cpu);
  pc = 0x4615d0; continue;
 }
 0x4615d0 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x461637; continue; }
  pc = 0x4615d8; continue;
 }
 0x4615d8 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.push(0x4615e2); f_0044d6a8(cpu);
  pc = 0x46162b; continue;
 }
 0x4615e4 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x461605; continue; }
  pc = 0x4615e8; continue;
 }
 0x4615e8 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x5c9084u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5c9088u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x461603); f_00461154(cpu);
  pc = 0x46162b; continue;
 }
 0x461605 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x5b9aa0u32, v); }
  { let v: u32 = cpu.r32(0x5c9084u32); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x5c9088u32); cpu.ecx = v; }
  cpu.push(0x46162b); f_00461154(cpu);
  pc = 0x46162b; continue;
 }
 0x46162b => {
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
 0x461637 => {
  cpu.push(0x46163c); f_00455328(cpu);
  cpu.poll(); pc = 0x46162b; continue;
 }
 0x46163e => {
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
pub fn f_0046164c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46164c); }
 let mut pc: u32 = 0x46164c;
 loop { match pc {
 0x46164c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.sar32(cpu.ebx, 16u32); cpu.ebx = v; }
  { let v: u32 = cpu.ecx & 0xffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  cpu.push(0x461669); f_00444928(cpu);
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
pub fn f_00461674(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x461674); }
 let mut pc: u32 = 0x461674;
 loop { match pc {
 0x461674 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, 0x2u32); }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  if !cpu.zf { pc = 0x46169d; continue; }
  pc = 0x461693; continue;
 }
 0x461693 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4616a7; continue;
 }
 0x46169d => {
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4616a7; continue;
 }
 0x4616a7 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x4616b8; continue; }
  pc = 0x4616ab; continue;
 }
 0x4616ab => {
  cpu.push(0x4616b0); f_0044f91c(cpu);
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if !cpu.zf { pc = 0x461751; continue; }
  pc = 0x4616b8; continue;
 }
 0x4616b8 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  cpu.push(0x4616c1); f_00445a68(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x461740; continue; }
  pc = 0x4616c9; continue;
 }
 0x4616c9 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x4616d2; continue; }
  pc = 0x4616cd; continue;
 }
 0x4616cd => {
  { let v: u32 = 0xffffffffu32; cpu.edi = v; }
  pc = 0x4616d2; continue;
 }
 0x4616d2 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff0u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  cpu.push(0x4616f7); f_00444ae4(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x461734; continue; }
  pc = 0x461702; continue;
 }
 0x461702 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x461709); f_00445af0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x461734; continue; }
  pc = 0x46170d; continue;
 }
 0x46170d => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x46171a; continue; }
  pc = 0x461711; continue;
 }
 0x461711 => {
  cpu.push(0x461716); f_0044f91c(cpu);
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if !cpu.zf { pc = 0x46172b; continue; }
  pc = 0x46171a; continue;
 }
 0x46171a => {
  cpu.push(0x46171f); f_0045c584(cpu);
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x461729); f_0045c598(cpu);
  cpu.poll(); pc = 0x461702; continue;
 }
 0x46172b => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x461734); f_00444ea8(cpu);
  pc = 0x461734; continue;
 }
 0x461734 => {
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
 0x461740 => {
  cpu.push(0x461745); f_0045c584(cpu);
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x46174f); f_0045c598(cpu);
  cpu.poll(); pc = 0x461734; continue;
 }
 0x461751 => {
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
pub fn f_00461760(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x461760); }
 let mut pc: u32 = 0x461760;
 loop { match pc {
 0x461760 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  cpu.push(0x461774); f_00407454(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x46177b); f_00407468(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x47ec8cu32; cpu.push(v); }
  cpu.push(0x461788); f_00442884(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x46178b; continue;
 }
 0x46178b => {
  cpu.push(0x461790); f_0045c584(cpu);
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x46179a); f_0045c598(cpu);
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x4617a7; continue; }
  pc = 0x46179e; continue;
 }
 0x46179e => {
  cpu.push(0x4617a3); f_0044f91c(cpu);
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if !cpu.zf { pc = 0x4617b0; continue; }
  pc = 0x4617a7; continue;
 }
 0x4617a7 => {
  cpu.push(0x4617ac); f_00407468(cpu);
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.zf { cpu.poll(); pc = 0x46178b; continue; }
  pc = 0x4617b0; continue;
 }
 0x4617b0 => {
  cpu.push(0x4617b5); f_00407454(cpu);
  { cpu.sub32(cpu.edi, cpu.eax); }
  if !cpu.zf { pc = 0x4617ce; continue; }
  pc = 0x4617b9; continue;
 }
 0x4617b9 => {
  { let v: u32 = cpu.r32(0x5c9070u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u8 = (cpu.zf) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  cpu.push(0x4617ce); f_0044a4c0(cpu);
  pc = 0x4617ce; continue;
 }
 0x4617ce => {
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
pub fn f_004617dc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4617dc); }
 let mut pc: u32 = 0x4617dc;
 loop { match pc {
 0x4617dc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4617e6); f_0045c584(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47ecaeu32; cpu.push(v); }
  cpu.push(0x4617f6); f_00442884(cpu);
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  cpu.push(0x461804); f_00461760(cpu);
  cpu.push(0x461809); f_0045c584(cpu);
  cpu.push(0x46180e); f_0045c3cc(cpu);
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
pub fn f_00461818(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x461818); }
 let mut pc: u32 = 0x461818;
 loop { match pc {
 0x461818 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffffeu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  cpu.push(0x46183b); f_00453dac(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x46184e; continue; }
  pc = 0x461841; continue;
 }
 0x461841 => {
  cpu.push(0x461846); f_0044f91c(cpu);
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if !cpu.zf { pc = 0x4618c2; continue; }
  pc = 0x46184e; continue;
 }
 0x46184e => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x47ecd0u32; cpu.push(v); }
  cpu.push(0x461859); f_00442884(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x46186f); f_0044a570(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.edi, 0x20u32); }
  { let v: u32 = cpu.eax; cpu.w32(0x5c9070u32, v); }
  if !cpu.zf { pc = 0x461889; continue; }
  pc = 0x46187f; continue;
 }
 0x46187f => {
  { cpu.and32(cpu.edi, 0x40u32); }
  if cpu.zf { pc = 0x46189e; continue; }
  pc = 0x461887; continue;
 }
 0x461887 => {
  pc = 0x461892; continue;
 }
 0x461889 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  cpu.push(0x461892); f_00461760(cpu);
  pc = 0x461892; continue;
 }
 0x461892 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46189e => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x4617dcu32; cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x8u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x80b0u32; cpu.eax = v; }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x4618c0); f_0045c310(cpu);
  cpu.poll(); pc = 0x461892; continue;
 }
 0x4618c2 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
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
pub fn f_004618d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4618d0); }
 let mut pc: u32 = 0x4618d0;
 loop { match pc {
 0x4618d0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = 0xdu32; cpu.eax = v; }
  cpu.push(0x4618e4); f_0045e708(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4619d9; continue; }
  pc = 0x4618ec; continue;
 }
 0x4618ec => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x4618f3); f_00460090(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x461922; continue; }
  pc = 0x4618f7; continue;
 }
 0x4618f7 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x4618fe); f_0045f848(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4619bc; continue; }
  pc = 0x461906; continue;
 }
 0x461906 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x46191d); f_0045f764(cpu);
  pc = 0x4619a6; continue;
 }
 0x461922 => {
  { let v: u32 = 0x32u32; cpu.eax = v; }
  cpu.push(0x46192c); f_0045e708(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x461937); f_0045f848(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x46198f; continue; }
  pc = 0x46193f; continue;
 }
 0x46193f => {
  { let v: u32 = 0x5u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  cpu.push(0x46194b); f_00459f80(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x461964; continue; }
  pc = 0x461950; continue;
 }
 0x461950 => {
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  { let v: u32 = cpu.esi | 0x1000000u32; cpu.esi = v; }
  { let v: u32 = 0x5u32; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  cpu.push(0x461964); f_00459f80(cpu);
  pc = 0x461964; continue;
 }
 0x461964 => {
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x46197d; continue; }
  pc = 0x461969; continue;
 }
 0x461969 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x461970); f_00459fc8(cpu);
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x46197b); f_0042c0bc(cpu);
  pc = 0x4619a6; continue;
 }
 0x46197d => {
  { let v: u32 = 0x140u32; cpu.eax = v; }
  { let v: u32 = 0xd8u32; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4619a6; continue;
 }
 0x46198f => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x4619a6); f_0045f764(cpu);
  pc = 0x4619a6; continue;
 }
 0x4619a6 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  cpu.push(0x4619b1); f_00460ffc(cpu);
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4619bc => {
  { let v = 0x7b7u32; cpu.push(v); }
  { let v = 0x47ec39u32; cpu.push(v); }
  cpu.push(0x4619cb); f_00442884(cpu);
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
 0x4619d9 => {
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
pub fn f_004619e4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4619e4); }
 let mut pc: u32 = 0x4619e4;
 loop { match pc {
 0x4619e4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = 0xdu32; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  cpu.push(0x4619fa); f_0045e708(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x461a89; continue; }
  pc = 0x461a02; continue;
 }
 0x461a02 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x461a1a; continue; }
  pc = 0x461a06; continue;
 }
 0x461a06 => {
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if cpu.zf { pc = 0x461a6c; continue; }
  pc = 0x461a0f; continue;
 }
 0x461a0f => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x461a16); f_0042c464(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x461a4f; continue; }
  pc = 0x461a1a; continue;
 }
 0x461a1a => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x461a27; continue; }
  pc = 0x461a1e; continue;
 }
 0x461a1e => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x461a25); f_0042c464(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x461a27; continue;
 }
 0x461a27 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x461a2e); f_00459fc8(cpu);
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x461a39); f_0042c0bc(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  cpu.push(0x461a44); f_00460ffc(cpu);
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x461a4f => {
  { let v = 0x7d1u32; cpu.push(v); }
  { let v = 0x47ec39u32; cpu.push(v); }
  cpu.push(0x461a5e); f_00442884(cpu);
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
 0x461a6c => {
  { let v = 0x7d0u32; cpu.push(v); }
  { let v = 0x47ec39u32; cpu.push(v); }
  cpu.push(0x461a7b); f_00442884(cpu);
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
 0x461a89 => {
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
pub fn f_00461a94(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x461a94); }
 let mut pc: u32 = 0x461a94;
 loop { match pc {
 0x461a94 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, 0xffffffffu32); }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  if !cpu.zf { pc = 0x461ae9; continue; }
  pc = 0x461ab0; continue;
 }
 0x461ab0 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub32(cpu.edx, 0xffffffffu32); }
  if !cpu.zf { pc = 0x461abe; continue; }
  pc = 0x461aba; continue;
 }
 0x461aba => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x461adc; continue; }
  pc = 0x461abe; continue;
 }
 0x461abe => {
  { let v = 0x7e7u32; cpu.push(v); }
  { let v = 0x47ec39u32; cpu.push(v); }
  cpu.push(0x461acd); f_00442884(cpu);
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
 0x461adc => {
  cpu.push(0x461ae1); f_0045f848(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x461b4d; continue; }
  pc = 0x461ae9; continue;
 }
 0x461ae9 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x461af0); f_0045f848(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x461b33; continue; }
  pc = 0x461af4; continue;
 }
 0x461af4 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x461b15; continue; }
  pc = 0x461af8; continue;
 }
 0x461af8 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x461b09); f_0045f024(cpu);
  pc = 0x461b09; continue;
 }
 0x461b09 => {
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
 0x461b15 => {
  { let v = 0x7edu32; cpu.push(v); }
  { let v = 0x47ec39u32; cpu.push(v); }
  cpu.push(0x461b24); f_00442884(cpu);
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
 0x461b33 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx | 0x1000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  cpu.push(0x461b4b); f_00461c34(cpu);
  cpu.poll(); pc = 0x461b09; continue;
 }
 0x461b4d => {
  { let v = 0x7e8u32; cpu.push(v); }
  { let v = 0x47ec39u32; cpu.push(v); }
  cpu.push(0x461b5c); f_00442884(cpu);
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
pub fn f_00461b6c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x461b6c); }
 let mut pc: u32 = 0x461b6c;
 loop { match pc {
 0x461b6c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = 0xffffffffu32; cpu.ebx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x461b7c; continue;
 }
 0x461b7c => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x461b83); f_0045a72c(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x461ba3; continue; }
  pc = 0x461b8a; continue;
 }
 0x461b8a => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x461ba1); f_0045a020(cpu);
  cpu.poll(); pc = 0x461b7c; continue;
 }
 0x461ba3 => {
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
pub fn f_00461bb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x461bb0); }
 let mut pc: u32 = 0x461bb0;
 loop { match pc {
 0x461bb0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  cpu.push(0x461bce); f_0045abf0(cpu);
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
pub fn f_00461bdc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x461bdc); }
 let mut pc: u32 = 0x461bdc;
 loop { match pc {
 0x461bdc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  cpu.push(0x461bfa); f_0043633c(cpu);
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
pub fn f_00461c08(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x461c08); }
 let mut pc: u32 = 0x461c08;
 loop { match pc {
 0x461c08 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  cpu.push(0x461c26); f_0045a920(cpu);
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
pub fn f_00461c34(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x461c34); }
 let mut pc: u32 = 0x461c34;
 loop { match pc {
 0x461c34 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  if cpu.zf { pc = 0x461c73; continue; }
  pc = 0x461c46; continue;
 }
 0x461c46 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x461c4d); f_0042c424(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x461c9b; continue; }
  pc = 0x461c55; continue;
 }
 0x461c55 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x461c5c); f_00459fc8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x461c71); f_0045a020(cpu);
  pc = 0x461c8f; continue;
 }
 0x461c73 => {
  { cpu.sub32(cpu.ecx, 0xffffffffu32); }
  if cpu.zf { pc = 0x461cb9; continue; }
  pc = 0x461c78; continue;
 }
 0x461c78 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  cpu.push(0x461c8f); f_0045a020(cpu);
  pc = 0x461c8f; continue;
 }
 0x461c8f => {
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
 0x461c9b => {
  { let v = 0x835u32; cpu.push(v); }
  { let v = 0x47ec39u32; cpu.push(v); }
  cpu.push(0x461caa); f_00442884(cpu);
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
 0x461cb9 => {
  { let v = 0x82fu32; cpu.push(v); }
  { let v = 0x47ec39u32; cpu.push(v); }
  cpu.push(0x461cc8); f_00442884(cpu);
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
pub fn f_00461cd8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x461cd8); }
 let mut pc: u32 = 0x461cd8;
 loop { match pc {
 0x461cd8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x461ce4); f_00440f70(cpu);
  cpu.push(0x461ce9); f_0042fbc8(cpu);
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
pub fn f_00461cf4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x461cf4); }
 let mut pc: u32 = 0x461cf4;
 loop { match pc {
 0x461cf4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x461cfe); f_0045c584(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  cpu.push(0x461d0a); f_0045c598(cpu);
  { let v: u32 = 0x8u32; cpu.eax = v; }
  cpu.push(0x461d14); f_0044cf90(cpu);
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  cpu.push(0x461d1c); f_004540fc(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x461d23); f_0045c3cc(cpu);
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
pub fn f_00461d30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x461d30); }
 let mut pc: u32 = 0x461d30;
 loop { match pc {
 0x461d30 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x28u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  if cpu.zf { pc = 0x461d5d; continue; }
  pc = 0x461d50; continue;
 }
 0x461d50 => {
  cpu.push(0x461d55); f_0044f91c(cpu);
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if !cpu.zf { pc = 0x461edf; continue; }
  pc = 0x461d5d; continue;
 }
 0x461d5d => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = 0x200u32; cpu.ecx = v; }
  cpu.push(0x461d6f); f_0045e4e8(cpu);
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x461d81; continue; }
  pc = 0x461d73; continue;
 }
 0x461d73 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 3u32); cpu.esi = v; }
  pc = 0x461d8d; continue;
 }
 0x461d81 => {
  { let v: u32 = 0x5bdd68u32; cpu.eax = v; }
  cpu.push(0x461d8b); f_00428a90(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x461d8d; continue;
 }
 0x461d8d => {
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x461d9d); f_0044cc10(cpu);
  { let v: u32 = 0x8u32; cpu.eax = v; }
  cpu.push(0x461da7); f_0044cf90(cpu);
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.edx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x461dc5); f_0044fa30(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xffffffecu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  cpu.push(0x461df9); f_0045f990(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x461ec1; continue; }
  pc = 0x461e04; continue;
 }
 0x461e04 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x461e12); f_004601dc(cpu);
  cpu.push(0x461e17); f_0043616c(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x461e28; continue; }
  pc = 0x461e1b; continue;
 }
 0x461e1b => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x3e3u32; cpu.edx = v; }
  cpu.push(0x461e28); f_004545b0(cpu);
  pc = 0x461e28; continue;
 }
 0x461e28 => {
  { cpu.and32(cpu.edi, 0x2u32); }
  if !cpu.zf { pc = 0x461e90; continue; }
  pc = 0x461e34; continue;
 }
 0x461e34 => {
  { cpu.and32(cpu.edi, 0x1u32); }
  if !cpu.zf { pc = 0x461e44; continue; }
  pc = 0x461e3c; continue;
 }
 0x461e3c => {
  cpu.push(0x461e41); f_0044f930(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x461e44; continue;
 }
 0x461e44 => {
  cpu.push(0x461e49); f_0045c584(cpu);
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x461e53); f_0045c598(cpu);
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x461e60; continue; }
  pc = 0x461e57; continue;
 }
 0x461e57 => {
  cpu.push(0x461e5c); f_0044f91c(cpu);
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if !cpu.zf { pc = 0x461e7c; continue; }
  pc = 0x461e60; continue;
 }
 0x461e60 => {
  { cpu.and32(cpu.edi, 0x1u32); }
  if !cpu.zf { pc = 0x461e74; continue; }
  pc = 0x461e68; continue;
 }
 0x461e68 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  cpu.push(0x461e70); f_0044f944(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x461e7c; continue; }
  pc = 0x461e74; continue;
 }
 0x461e74 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.eax, 0x0u32); }
  if (cpu.sf == cpu.of) { cpu.poll(); pc = 0x461e44; continue; }
  pc = 0x461e7c; continue;
 }
 0x461e7c => {
  { let v: u32 = 0x8u32; cpu.eax = v; }
  cpu.push(0x461e86); f_0044cf90(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  cpu.push(0x461e8e); f_004540fc(cpu);
  pc = 0x461eb5; continue;
 }
 0x461e90 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x461cf4u32; cpu.edx = v; }
  { let v: u32 = 0x8u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x80b0u32; cpu.eax = v; }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x461eb5); f_0045c310(cpu);
  pc = 0x461eb5; continue;
 }
 0x461eb5 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x461ec1 => {
  { let v = 0x898u32; cpu.push(v); }
  { let v = 0x47ec39u32; cpu.push(v); }
  cpu.push(0x461ed0); f_00442884(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x461edf => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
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
pub fn f_00461eec(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x461eec); }
 let mut pc: u32 = 0x461eec;
 loop { match pc {
 0x461eec => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x48u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0xffffffb8u32.wrapping_add(cpu.ebp); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.edx, cpu.edx); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  if cpu.zf { pc = 0x4624e4; continue; }
  pc = 0x461f0f; continue;
 }
 0x461f0f => {
  { let v: u32 = cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x4624bf; continue; }
  pc = 0x461f1b; continue;
 }
 0x461f1b => {
  { let v: u32 = cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xfffffffeu32); }
  if cpu.zf { pc = 0x4624ac; continue; }
  pc = 0x461f27; continue;
 }
 0x461f27 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x461f38; continue; }
  pc = 0x461f2b; continue;
 }
 0x461f2b => {
  cpu.push(0x461f30); f_0044f91c(cpu);
  { cpu.sub32(cpu.esi, cpu.eax); }
  if !cpu.zf { pc = 0x4624a0; continue; }
  pc = 0x461f38; continue;
 }
 0x461f38 => {
  { cpu.sub32(cpu.edi, 0x3u32); }
  if cpu.zf { pc = 0x461f54; continue; }
  pc = 0x461f3d; continue;
 }
 0x461f3d => {
  cpu.push(0x461f42); f_00436140(cpu);
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x461f54; continue; }
  pc = 0x461f47; continue;
 }
 0x461f47 => {
  cpu.push(0x461f4c); f_004324dc(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46244d; continue; }
  pc = 0x461f54; continue;
 }
 0x461f54 => {
  { let v: u32 = 0xffffffbcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0xffffffb8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  cpu.push(0x461f61); f_0044e414(cpu);
  { cpu.sub32(cpu.edi, 0x3u32); }
  if cpu.zf { pc = 0x461f7b; continue; }
  pc = 0x461f66; continue;
 }
 0x461f66 => {
  { let v: u32 = 0xffffffbcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0xffffffb8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  cpu.push(0x461f76); f_00439f04(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x461f8b; continue;
 }
 0x461f7b => {
  { let v: u32 = 0xffffffbcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0xffffffb8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  cpu.push(0x461f88); f_00439f04(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x461f8b; continue;
 }
 0x461f8b => {
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x462441; continue; }
  pc = 0x461f97; continue;
 }
 0x461f97 => {
  { cpu.sub32(cpu.edi, 0x3u32); }
  if cpu.zf { pc = 0x461fc8; continue; }
  pc = 0x461f9c; continue;
 }
 0x461f9c => {
  cpu.push(0x461fa1); f_00431b8c(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x461fa9; continue; }
  pc = 0x461fa5; continue;
 }
 0x461fa5 => {
  { let v: u8 = (cpu.eax as u8) ^ (cpu.eax as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x461fab; continue;
 }
 0x461fa9 => {
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x461fab; continue;
 }
 0x461fab => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5c906cu32, v); }
  cpu.push(0x461fbe); f_0045c584(cpu);
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x461fc8); f_0045c598(cpu);
  pc = 0x461fc8; continue;
 }
 0x461fc8 => {
  { let v: u32 = cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x461fd2); f_0045e544(cpu);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x461fe2; continue; }
  pc = 0x461fd7; continue;
 }
 0x461fd7 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x461fe2; continue; }
  pc = 0x461fdb; continue;
 }
 0x461fdb => {
  cpu.push(0x461fe0); f_0044f91c(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x461fe2; continue;
 }
 0x461fe2 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x461fed; continue;
 }
 0x461fed => {
  { let v: u32 = cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x461ff7); f_0045e544(cpu);
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x462423; continue; }
  pc = 0x462002; continue;
 }
 0x462002 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x462019; continue; }
  pc = 0x462009; continue;
 }
 0x462009 => {
  cpu.push(0x46200e); f_0044f91c(cpu);
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if !cpu.zf { pc = 0x46241e; continue; }
  pc = 0x462019; continue;
 }
 0x462019 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x3u32); }
  if cpu.zf { pc = 0x462032; continue; }
  pc = 0x462021; continue;
 }
 0x462021 => {
  { let v: u32 = cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.push(0x46202e); f_00445a68(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x462039; continue; }
  pc = 0x462032; continue;
 }
 0x462032 => {
  { let v: u8 = (cpu.eax as u8) ^ (cpu.eax as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xffffffc8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46207b; continue;
 }
 0x462039 => {
  cpu.push(0x46203e); f_00431b64(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x462049; continue; }
  pc = 0x462042; continue;
 }
 0x462042 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  cpu.push(0x462049); f_00445198(cpu);
  pc = 0x462049; continue;
 }
 0x462049 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff0u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = 0xffffffffu32; cpu.esi = v; }
  { let v: u32 = cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x3u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.push(0x462076); f_00444ae4(cpu);
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xffffffc8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46207b; continue;
 }
 0x46207b => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x3u32); }
  if cpu.zf { pc = 0x46209d; continue; }
  pc = 0x462083; continue;
 }
 0x462083 => {
  { let v: u32 = cpu.r32(0x5b982cu32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x46209d; continue; }
  pc = 0x46208c; continue;
 }
 0x46208c => {
  { let v: u8 = cpu.r8(0xffffffc8u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x46209d; continue; }
  pc = 0x462093; continue;
 }
 0x462093 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  pc = 0x462129; continue;
 }
 0x46209d => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x5bdd68u32; cpu.ecx = v; }
  { let v: u32 = 0x200u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x4620b7); f_0045e514(cpu);
  { let v: u32 = 0x8u32; cpu.eax = v; }
  cpu.push(0x4620c1); f_0044cf90(cpu);
  { let v: u32 = cpu.r32(0xffffffb8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  cpu.push(0x4620d1); f_0044fa30(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xffffffecu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  cpu.push(0x462101); f_0045f990(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x462400; continue; }
  pc = 0x462110; continue;
 }
 0x462110 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0xffffffbcu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xffffffb8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x46211d); f_004601dc(cpu);
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x3e3u32; cpu.edx = v; }
  cpu.push(0x462129); f_004545b0(cpu);
  pc = 0x462129; continue;
 }
 0x462129 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x3u32); }
  if cpu.zf { pc = 0x462206; continue; }
  pc = 0x462135; continue;
 }
 0x462135 => {
  cpu.push(0x46213a); f_0044f930(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x462141); f_0044e214(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x462158; continue; }
  pc = 0x46214b; continue;
 }
 0x46214b => {
  { let v: u32 = 0x5bdd68u32; cpu.eax = v; }
  cpu.push(0x462155); f_00428a90(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x462158; continue;
 }
 0x462158 => {
  { let v: u32 = 0x1e0u32; cpu.esi = v; }
  { let v: u8 = cpu.r8(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ebx = (cpu.ebx & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x462160; continue;
 }
 0x462160 => {
  cpu.push(0x462165); f_0045c584(cpu);
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x46216f); f_0045c598(cpu);
  { let v: u32 = cpu.edi; cpu.eax = v; }
  cpu.push(0x462176); f_0044f944(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4621ed; continue; }
  pc = 0x46217e; continue;
 }
 0x46217e => {
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x4621e8; continue; }
  pc = 0x462185; continue;
 }
 0x462185 => {
  { cpu.and8(((cpu.ebx >> 8) as u8), ((cpu.ebx >> 8) as u8)); }
  if !cpu.zf { pc = 0x46219a; continue; }
  pc = 0x462189; continue;
 }
 0x462189 => {
  cpu.push(0x46218e); f_00431b8c(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46219a; continue; }
  pc = 0x462192; continue;
 }
 0x462192 => {
  { let v: u8 = ((cpu.ebx >> 8) as u8); cpu.w8(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4621f0; continue;
 }
 0x46219a => {
  { let v: u8 = cpu.r8(0xffffffc8u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x4621bb; continue; }
  pc = 0x4621a1; continue;
 }
 0x4621a1 => {
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.eax, 0x0u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { cpu.poll(); pc = 0x462160; continue; }
  pc = 0x4621b3; continue;
 }
 0x4621b3 => {
  { let v: u8 = ((cpu.ebx >> 8) as u8); cpu.w8(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4621f0; continue;
 }
 0x4621bb => {
  { let v: u32 = cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  cpu.push(0x4621c3); f_00445af0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x462160; continue; }
  pc = 0x4621c7; continue;
 }
 0x4621c7 => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4621e3; continue; }
  pc = 0x4621ce; continue;
 }
 0x4621ce => {
  { let v: u32 = cpu.r32(0x5b9830u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4621de; continue; }
  pc = 0x4621d7; continue;
 }
 0x4621d7 => {
  { let v: u8 = (cpu.eax as u8) ^ (cpu.eax as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xffffffc8u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x462160; continue;
 }
 0x4621de => {
  { let v: u8 = ((cpu.ebx >> 8) as u8); cpu.w8(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4621f0; continue;
 }
 0x4621e3 => {
  { let v: u8 = ((cpu.ebx >> 8) as u8); cpu.w8(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4621f0; continue;
 }
 0x4621e8 => {
  { let v: u8 = ((cpu.ebx >> 8) as u8); cpu.w8(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4621f0; continue;
 }
 0x4621ed => {
  { let v: u8 = ((cpu.ebx >> 8) as u8); cpu.w8(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4621f0; continue;
 }
 0x4621f0 => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x4623b9; continue; }
  pc = 0x4621fc; continue;
 }
 0x4621fc => {
  cpu.push(0x462201); f_0044e1bc(cpu);
  pc = 0x4623b9; continue;
 }
 0x462206 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  pc = 0x462209; continue;
 }
 0x462209 => {
  cpu.push(0x46220e); f_00436428(cpu);
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.edx))); }
  if cpu.zf { pc = 0x4623b6; continue; }
  pc = 0x462219; continue;
 }
 0x462219 => {
  { cpu.sub32(cpu.r32(0x5c906cu32), 0x1u32); }
  if cpu.zf { pc = 0x462230; continue; }
  pc = 0x462222; continue;
 }
 0x462222 => {
  { let v: u32 = 0xffffffc0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0xffffffc4u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46232b; continue;
 }
 0x462230 => {
  { let v: u32 = 0x8u32; cpu.eax = v; }
  cpu.push(0x46223a); f_0044cf90(cpu);
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  cpu.push(0x462242); f_004540fc(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c906cu32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.edx, 0x1u32); }
  if cpu.zf { pc = 0x46225d; continue; }
  pc = 0x462252; continue;
 }
 0x462252 => {
  { let v: u32 = 0xffffffc0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0xffffffc4u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46227e; continue;
 }
 0x46225d => {
  cpu.push(0x462262); f_0045c584(cpu);
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x46226c); f_0045c598(cpu);
  { cpu.sub32(cpu.r32(0x5c906cu32), 0x1u32); }
  if cpu.zf { cpu.poll(); pc = 0x46225d; continue; }
  pc = 0x462275; continue;
 }
 0x462275 => {
  { let v: u32 = 0xffffffc0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0xffffffc4u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46227e; continue;
 }
 0x46227e => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  cpu.push(0x46228a); f_0044e414(cpu);
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  cpu.push(0x462296); f_00439f04(cpu);
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if !cpu.zf { pc = 0x4623b1; continue; }
  pc = 0x4622a1; continue;
 }
 0x4622a1 => {
  { let v: u32 = cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = 0x200u32; cpu.ecx = v; }
  cpu.push(0x4622b3); f_0045e4e8(cpu);
  { let v: u32 = 0x8u32; cpu.eax = v; }
  cpu.push(0x4622bd); f_0044cf90(cpu);
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffb8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  cpu.push(0x4622d0); f_0044fa30(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xffffffecu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  cpu.push(0x462303); f_0045f990(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x462393; continue; }
  pc = 0x462312; continue;
 }
 0x462312 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0xffffffbcu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xffffffb8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x46231f); f_004601dc(cpu);
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x3e3u32; cpu.edx = v; }
  cpu.push(0x46232b); f_004545b0(cpu);
  pc = 0x46232b; continue;
 }
 0x46232b => {
  cpu.push(0x462330); f_0045c584(cpu);
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x46233a); f_0045c598(cpu);
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  cpu.push(0x462346); f_0044e414(cpu);
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x46235b; continue; }
  pc = 0x462350; continue;
 }
 0x462350 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.esi); }
  if cpu.zf { pc = 0x46237e; continue; }
  pc = 0x462359; continue;
 }
 0x462359 => {
  pc = 0x462360; continue;
 }
 0x46235b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  pc = 0x462360; continue;
 }
 0x462360 => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  cpu.push(0x462372); f_00454330(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffbcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffb8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x46237e; continue;
 }
 0x46237e => {
  cpu.push(0x462383); f_0043a170(cpu);
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.edx))); }
  if cpu.zf { cpu.poll(); pc = 0x462209; continue; }
  pc = 0x46238e; continue;
 }
 0x46238e => {
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4623b9; continue;
 }
 0x462393 => {
  { let v = 0x973u32; cpu.push(v); }
  { let v = 0x47ec39u32; cpu.push(v); }
  cpu.push(0x4623a2); f_00442884(cpu);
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
 0x4623b1 => {
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4623b9; continue;
 }
 0x4623b6 => {
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x4623b9; continue;
 }
 0x4623b9 => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4623d2; continue; }
  pc = 0x4623c0; continue;
 }
 0x4623c0 => {
  { let v: u32 = 0x8u32; cpu.eax = v; }
  cpu.push(0x4623ca); f_0044cf90(cpu);
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  cpu.push(0x4623d2); f_004540fc(cpu);
  pc = 0x4623d2; continue;
 }
 0x4623d2 => {
  { let v: u8 = cpu.r8(0xffffffc8u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x4623f4; continue; }
  pc = 0x4623d9; continue;
 }
 0x4623d9 => {
  cpu.push(0x4623de); f_00431b64(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4623e9; continue; }
  pc = 0x4623e2; continue;
 }
 0x4623e2 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  cpu.push(0x4623e9); f_004452bc(cpu);
  pc = 0x4623e9; continue;
 }
 0x4623e9 => {
  { let v: u32 = cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  cpu.push(0x4623f4); f_00444ea8(cpu);
  pc = 0x4623f4; continue;
 }
 0x4623f4 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x461fed; continue;
 }
 0x462400 => {
  { let v = 0x94du32; cpu.push(v); }
  { let v = 0x47ec39u32; cpu.push(v); }
  cpu.push(0x46240f); f_00442884(cpu);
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
 0x46241e => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x462426; continue;
 }
 0x462423 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x462426; continue;
 }
 0x462426 => {
  { cpu.sub32(cpu.edi, 0x3u32); }
  if cpu.zf { pc = 0x462435; continue; }
  pc = 0x46242b; continue;
 }
 0x46242b => {
  { let v: u32 = 0x0u32; cpu.w32(0x5c906cu32, v); }
  pc = 0x462435; continue;
 }
 0x462435 => {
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
 0x462441 => {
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
 0x46244d => {
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = 0x1au32; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5c9068u32, v); }
  cpu.push(0x462462); f_0045e708(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xffffffe8u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x87u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  cpu.push(0x46248d); f_00428be8(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c9068u32, v); }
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
 0x4624a0 => {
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
 0x4624ac => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c906cu32, v); }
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
 0x4624bf => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c906cu32, v); }
  cpu.push(0x4624ce); f_0045c584(cpu);
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x4624d8); f_0045c598(cpu);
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
 0x4624e4 => {
  { let v = 0x8eau32; cpu.push(v); }
  { let v = 0x47ec39u32; cpu.push(v); }
  cpu.push(0x4624f3); f_00442884(cpu);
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
pub fn f_00462504(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x462504); }
 let mut pc: u32 = 0x462504;
 loop { match pc {
 0x462504 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { cpu.sub32(cpu.edx, 0xffffffffu32); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  if !cpu.zf { pc = 0x462515; continue; }
  pc = 0x462511; continue;
 }
 0x462511 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x46253a; continue; }
  pc = 0x462515; continue;
 }
 0x462515 => {
  { cpu.sub32(cpu.edx, 0xffffffffu32); }
  if cpu.zf { pc = 0x462556; continue; }
  pc = 0x46251a; continue;
 }
 0x46251a => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x462530); f_0042c2f8(cpu);
  pc = 0x462530; continue;
 }
 0x462530 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x46253a => {
  { let v = 0x9d7u32; cpu.push(v); }
  { let v = 0x47ec39u32; cpu.push(v); }
  cpu.push(0x462549); f_00442884(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x462556 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x46256a); f_0045f530(cpu);
  cpu.poll(); pc = 0x462530; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046256c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46256c); }
 let mut pc: u32 = 0x46256c;
 loop { match pc {
 0x46256c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x479ec4u32, v); }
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
pub fn f_00462584(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x462584); }
 let mut pc: u32 = 0x462584;
 loop { match pc {
 0x462584 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x46259c); f_004425b0(cpu);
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
pub fn f_004625a8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4625a8); }
 let mut pc: u32 = 0x4625a8;
 loop { match pc {
 0x4625a8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  cpu.push(0x4625b0); f_0044f9a0(cpu);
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
pub fn f_004625bc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4625bc); }
 let mut pc: u32 = 0x4625bc;
 loop { match pc {
 0x4625bc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x479ec8u32, v); }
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
pub fn f_004625d4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4625d4); }
 let mut pc: u32 = 0x4625d4;
 loop { match pc {
 0x4625d4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  cpu.push(0x4625e0); f_004300c0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x462605; continue; }
  pc = 0x4625e4; continue;
 }
 0x4625e4 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  cpu.push(0x4625eb); f_0045ddd4(cpu);
  { cpu.sub32(cpu.ebx, 0x2u32); }
  { let v: u32 = 0x0u32; cpu.eax = v; }
  { let v: u8 = (cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.push(0x4625fb); f_0045b578(cpu);
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x462605 => {
  cpu.push(0x46260a); f_0042fdb0(cpu);
  cpu.push(0x46260f); f_0045c584(cpu);
  { let v: u32 = 0x2u32; cpu.edx = v; }
  cpu.push(0x462619); f_0045c598(cpu);
  cpu.poll(); pc = 0x4625e4; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0046261c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46261c); }
 let mut pc: u32 = 0x46261c;
 loop { match pc {
 0x46261c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  cpu.push(0x462624); f_004424a4(cpu);
  cpu.push(0x462629); f_0045b698(cpu);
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
pub fn f_00462634(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x462634); }
 let mut pc: u32 = 0x462634;
 loop { match pc {
 0x462634 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x5bdd48u32); cpu.eax = v; }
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
pub fn f_00462648(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x462648); }
 let mut pc: u32 = 0x462648;
 loop { match pc {
 0x462648 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.push(0x462655); f_0045ddd4(cpu);
  { let v: u32 = 0x11u32; cpu.eax = v; }
  cpu.push(0x46265f); f_0045b814(cpu);
  cpu.push(0x462664); f_0045c584(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x462680; continue; }
  pc = 0x462668; continue;
 }
 0x462668 => {
  cpu.push(0x46266d); f_0045c584(cpu);
  cpu.push(0x462672); f_0045c664(cpu);
  pc = 0x462672; continue;
 }
 0x462672 => {
  cpu.push(0x462677); f_0045b4dc(cpu);
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x462680 => {
  cpu.push(0x462685); f_0045c18c(cpu);
  cpu.poll(); pc = 0x462672; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00462688(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x462688); }
 let mut pc: u32 = 0x462688;
 loop { match pc {
 0x462688 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x462695); f_0045c584(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x462697; continue;
 }
 0x462697 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x4626a3); f_0045c598(cpu);
  { let v: u32 = cpu.r32(0x5c9064u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if cpu.zf { pc = 0x4626b6; continue; }
  pc = 0x4626af; continue;
 }
 0x4626af => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x4626b6); f_0045c2c4(cpu);
  pc = 0x4626b6; continue;
 }
 0x4626b6 => {
  { let v: u32 = cpu.r32(0x44u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  cpu.push(0x4626be); f_0044f91c(cpu);
  { cpu.sub32(cpu.esi, cpu.eax); }
  if !cpu.zf { pc = 0x4626e8; continue; }
  pc = 0x4626c2; continue;
 }
 0x4626c2 => {
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x4626d2); f_0044cc10(cpu);
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x462697; continue; }
  pc = 0x4626dc; continue;
 }
 0x4626dc => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x462697; continue; }
  pc = 0x4626e6; continue;
 }
 0x4626e6 => {
  pc = 0x4626f8; continue;
 }
 0x4626e8 => {
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = 0x20u32; cpu.eax = v; }
  cpu.push(0x4626f8); f_00461294(cpu);
  pc = 0x4626f8; continue;
 }
 0x4626f8 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x4626ff); f_0045c3cc(cpu);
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
pub fn f_0046270c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46270c); }
 let mut pc: u32 = 0x46270c;
 loop { match pc {
 0x46270c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x20u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x5c9064u32)); cpu.w32(0x5c9064u32, v); }
  { let v: u32 = cpu.r32(0x5c9074u32); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  if !cpu.zf { pc = 0x462830; continue; }
  pc = 0x462735; continue;
 }
 0x462735 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x462746; continue; }
  pc = 0x462739; continue;
 }
 0x462739 => {
  cpu.push(0x46273e); f_0044f91c(cpu);
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if !cpu.zf { pc = 0x462830; continue; }
  pc = 0x462746; continue;
 }
 0x462746 => {
  { cpu.and32(cpu.esi, 0x10u32); }
  if cpu.zf { pc = 0x462760; continue; }
  pc = 0x46274e; continue;
 }
 0x46274e => {
  { let v: u32 = 0x7u32; cpu.eax = v; }
  { let v: u32 = cpu.eax & cpu.esi; cpu.eax = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x462760); f_004600ec(cpu);
  pc = 0x462760; continue;
 }
 0x462760 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  cpu.push(0x462777); f_0045d59c(cpu);
  { cpu.and32(cpu.esi, 0x80u32); }
  if !cpu.zf { pc = 0x4627c4; continue; }
  pc = 0x462783; continue;
 }
 0x462783 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x46283d; continue; }
  pc = 0x46278b; continue;
 }
 0x46278b => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = 0x10u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x5c9064u32); cpu.esi = v; }
  { let v: u32 = 0x462688u32; cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x80b0u32; cpu.eax = v; }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x4627bf); f_0045c310(cpu);
  pc = 0x46283d; continue;
 }
 0x4627c4 => {
  { let v: u32 = cpu.r32(0x5c9064u32); cpu.esi = v; }
  pc = 0x4627ca; continue;
 }
 0x4627ca => {
  cpu.push(0x4627cf); f_0045c584(cpu);
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x4627d9); f_0045c598(cpu);
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x4627e6; continue; }
  pc = 0x4627dd; continue;
 }
 0x4627dd => {
  cpu.push(0x4627e2); f_0044f91c(cpu);
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if !cpu.zf { pc = 0x46281e; continue; }
  pc = 0x4627e6; continue;
 }
 0x4627e6 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x5c9064u32)); }
  if cpu.zf { pc = 0x4627f8; continue; }
  pc = 0x4627ee; continue;
 }
 0x4627ee => {
  cpu.push(0x4627f3); f_0045c584(cpu);
  cpu.push(0x4627f8); f_0045c2c4(cpu);
  pc = 0x4627f8; continue;
 }
 0x4627f8 => {
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x462808); f_0044cc10(cpu);
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x4627ca; continue; }
  pc = 0x462812; continue;
 }
 0x462812 => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x4627ca; continue; }
  pc = 0x46281c; continue;
 }
 0x46281c => {
  pc = 0x46283d; continue;
 }
 0x46281e => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x20u32; cpu.eax = v; }
  cpu.push(0x46282e); f_00461294(cpu);
  pc = 0x46283d; continue;
 }
 0x462830 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x46283d); f_00461294(cpu);
  pc = 0x46283d; continue;
 }
 0x46283d => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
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
pub fn f_0046284c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46284c); }
 let mut pc: u32 = 0x46284c;
 loop { match pc {
 0x46284c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff0u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  cpu.push(0x462883); f_0045d678(cpu);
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
pub fn f_00462890(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x462890); }
 let mut pc: u32 = 0x462890;
 loop { match pc {
 0x462890 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  cpu.push(0x4628ab); f_0045f848(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4628f7; continue; }
  pc = 0x4628b3; continue;
 }
 0x4628b3 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x4628d7; continue; }
  pc = 0x4628b7; continue;
 }
 0x4628b7 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x4628cb); f_0045f024(cpu);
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
 0x4628d7 => {
  { let v = 0xaf8u32; cpu.push(v); }
  { let v = 0x47ec39u32; cpu.push(v); }
  cpu.push(0x4628e6); f_00442884(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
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
 0x4628f7 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx | 0x1000000u32; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  cpu.push(0x46290f); f_004629ac(cpu);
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
pub fn f_0046291c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46291c); }
 let mut pc: u32 = 0x46291c;
 loop { match pc {
 0x46291c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  cpu.push(0x46293d); f_0045abf0(cpu);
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
pub fn f_0046294c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46294c); }
 let mut pc: u32 = 0x46294c;
 loop { match pc {
 0x46294c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  cpu.push(0x46296d); f_0043633c(cpu);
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
pub fn f_0046297c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46297c); }
 let mut pc: u32 = 0x46297c;
 loop { match pc {
 0x46297c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  cpu.push(0x46299d); f_0045a920(cpu);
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
pub fn f_004629ac(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4629ac); }
 let mut pc: u32 = 0x4629ac;
 loop { match pc {
 0x4629ac => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  if cpu.zf { pc = 0x4629f8; continue; }
  pc = 0x4629be; continue;
 }
 0x4629be => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x4629c5); f_0042c424(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x462a1d; continue; }
  pc = 0x4629cd; continue;
 }
 0x4629cd => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x4629d4); f_00459fc8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.ebx = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x4629ec); f_0045a020(cpu);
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
 0x4629f8 => {
  { cpu.sub32(cpu.ecx, 0xffffffffu32); }
  if !cpu.zf { pc = 0x462a3d; continue; }
  pc = 0x4629fd; continue;
 }
 0x4629fd => {
  { let v = 0xb2au32; cpu.push(v); }
  { let v = 0x47ec39u32; cpu.push(v); }
  cpu.push(0x462a0c); f_00442884(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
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
 0x462a1d => {
  { let v = 0xb30u32; cpu.push(v); }
  { let v = 0x47ec39u32; cpu.push(v); }
  cpu.push(0x462a2c); f_00442884(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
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
 0x462a3d => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v: u32 = 0x1u32; cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  cpu.push(0x462a57); f_0045a020(cpu);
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
pub fn f_00462a64(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x462a64); }
 let mut pc: u32 = 0x462a64;
 loop { match pc {
 0x462a64 => {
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
pub fn f_00462a70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x462a70); }
 let mut pc: u32 = 0x462a70;
 loop { match pc {
 0x462a70 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  cpu.push(0x462a82); f_00433524(cpu);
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
pub fn f_00462a8c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x462a8c); }
 let mut pc: u32 = 0x462a8c;
 loop { match pc {
 0x462a8c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff0u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  cpu.push(0x462ac3); f_004335a0(cpu);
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
pub fn f_00462ad0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x462ad0); }
 let mut pc: u32 = 0x462ad0;
 loop { match pc {
 0x462ad0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.sub32(cpu.eax, 0x0u32); }
  if (cpu.sf != cpu.of) { pc = 0x462add; continue; }
  pc = 0x462ad8; continue;
 }
 0x462ad8 => {
  { cpu.sub32(cpu.eax, 0x9u32); }
  if (cpu.sf != cpu.of) { pc = 0x462af8; continue; }
  pc = 0x462add; continue;
 }
 0x462add => {
  { let v = 0xb6fu32; cpu.push(v); }
  { let v = 0x47ec39u32; cpu.push(v); }
  cpu.push(0x462aec); f_00442884(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x462af8 => {
  cpu.push(0x462afd); f_0045df40(cpu);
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
pub fn f_00462b08(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x462b08); }
 let mut pc: u32 = 0x462b08;
 loop { match pc {
 0x462b08 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  cpu.push(0x462b1c); f_0040747c(cpu);
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x462b27); f_00440f70(cpu);
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u16 = cpu.r16(0x2u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  if !cpu.zf { pc = 0x462bbc; continue; }
  pc = 0x462b35; continue;
 }
 0x462b35 => {
  { let v: u32 = cpu.r32(0x5bdd44u32); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x462ba0; continue; }
  pc = 0x462b43; continue;
 }
 0x462b43 => {
  { let v: u32 = cpu.add32(cpu.ebx, 0x80000000u32); cpu.ebx = v; }
  { let v: u32 = cpu.adc32(cpu.ebx, 0x80000000u32); cpu.ebx = v; }
  { let v: u32 = cpu.sar32(cpu.ebx, 1u32); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.edx, 0x0u32); }
  if (cpu.sf != cpu.of) { pc = 0x462b94; continue; }
  pc = 0x462b5a; continue;
 }
 0x462b5a => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x462b5c; continue;
 }
 0x462b5c => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r16(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(2))) as i16 as i32 as u32; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(2))); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx & 0x1fu32; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x5u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(2))); cpu.edx = (cpu.edx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u32 = cpu.shl32(cpu.ecx, 16u32); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 16u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx & 0xffc0u32; cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 1u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 16u32); cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.edx, 16u32); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.ecx | cpu.edx; cpu.ecx = v; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(2)), v); }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.edi, 0x0u32); }
  if (cpu.sf == cpu.of) { cpu.poll(); pc = 0x462b5c; continue; }
  pc = 0x462b94; continue;
 }
 0x462b94 => {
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
 0x462ba0 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x462bb9; continue; }
  pc = 0x462bb7; continue;
 }
 0x462bb7 => {
  { cpu.movs(1, true); }
  pc = 0x462bb9; continue;
 }
 0x462bb9 => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  cpu.poll(); pc = 0x462b94; continue;
 }
 0x462bbc => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47ed0au32; cpu.ecx = v; }
  { let v = 0xb88u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x47ecefu32; cpu.push(v); }
  cpu.push(0x462bd4); f_00442884(cpu);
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
pub fn f_00462be4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x462be4); }
 let mut pc: u32 = 0x462be4;
 loop { match pc {
 0x462be4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  if cpu.zf { pc = 0x462bff; continue; }
  pc = 0x462bf6; continue;
 }
 0x462bf6 => {
  cpu.push(0x462bfb); f_0044f91c(cpu);
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if !cpu.zf { pc = 0x462c31; continue; }
  pc = 0x462bff; continue;
 }
 0x462bff => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x462c07; continue; }
  pc = 0x462c03; continue;
 }
 0x462c03 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x462c25; continue; }
  pc = 0x462c07; continue;
 }
 0x462c07 => {
  { let v = 0xbb4u32; cpu.push(v); }
  { let v = 0x47ec39u32; cpu.push(v); }
  cpu.push(0x462c16); f_00442884(cpu);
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
 0x462c25 => {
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
 0x462c31 => {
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
pub fn f_00462c40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x462c40); }
 let mut pc: u32 = 0x462c40;
 loop { match pc {
 0x462c40 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  cpu.push(0x462c52); f_0044aae0(cpu);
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
pub fn f_00462c5c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x462c5c); }
 let mut pc: u32 = 0x462c5c;
 loop { match pc {
 0x462c5c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  cpu.push(0x462c6e); f_0045e5c0(cpu);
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
pub fn f_00462c78(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x462c78); }
 let mut pc: u32 = 0x462c78;
 loop { match pc {
 0x462c78 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  cpu.push(0x462c8a); f_0045e690(cpu);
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
pub fn f_00462c94(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x462c94); }
 let mut pc: u32 = 0x462c94;
 loop { match pc {
 0x462c94 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  cpu.push(0x462ca6); f_0045be14(cpu);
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
pub fn f_00462cb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x462cb0); }
 let mut pc: u32 = 0x462cb0;
 loop { match pc {
 0x462cb0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = 0x5bdd68u32; cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = 0x200u32; cpu.ecx = v; }
  cpu.push(0x462cca); f_0045e4e8(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.eax = v; }
  cpu.push(0x462cd4); f_0043ff40(cpu);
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
pub fn f_00462ce0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x462ce0); }
 let mut pc: u32 = 0x462ce0;
 loop { match pc {
 0x462ce0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x462cec); f_0044b384(cpu);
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
pub fn f_00462cf8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x462cf8); }
 let mut pc: u32 = 0x462cf8;
 loop { match pc {
 0x462cf8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x462d04); f_0042de7c(cpu);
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
pub fn f_00462d10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x462d10); }
 let mut pc: u32 = 0x462d10;
 loop { match pc {
 0x462d10 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x462d1c); f_0042df08(cpu);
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
pub fn f_00462d28(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x462d28); }
 let mut pc: u32 = 0x462d28;
 loop { match pc {
 0x462d28 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  cpu.push(0x462d32); f_0043d368(cpu);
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
pub fn f_00462d3c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x462d3c); }
 let mut pc: u32 = 0x462d3c;
 loop { match pc {
 0x462d3c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x462d48); f_0042dfa4(cpu);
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
pub fn f_00462d54(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x462d54); }
 let mut pc: u32 = 0x462d54;
 loop { match pc {
 0x462d54 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x462d60); f_0042e040(cpu);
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
pub fn f_00462d6c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x462d6c); }
 let mut pc: u32 = 0x462d6c;
 loop { match pc {
 0x462d6c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x462d78); f_0042e0cc(cpu);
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
pub fn f_00462d84(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x462d84); }
 let mut pc: u32 = 0x462d84;
 loop { match pc {
 0x462d84 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x462da1; continue; }
  pc = 0x462d91; continue;
 }
 0x462d91 => {
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if cpu.zf { pc = 0x462ddd; continue; }
  pc = 0x462d96; continue;
 }
 0x462d96 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x462d9d); f_0042c464(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x462dc0; continue; }
  pc = 0x462da1; continue;
 }
 0x462da1 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x462dae; continue; }
  pc = 0x462da5; continue;
 }
 0x462da5 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x462dac); f_0042c464(cpu);
  pc = 0x462db0; continue;
 }
 0x462dae => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x462db0; continue;
 }
 0x462db0 => {
  cpu.push(0x462db5); f_0042e1a4(cpu);
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x462dc0 => {
  { let v = 0xc4bu32; cpu.push(v); }
  { let v = 0x47ec39u32; cpu.push(v); }
  cpu.push(0x462dcf); f_00442884(cpu);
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
 0x462ddd => {
  { let v = 0xc4au32; cpu.push(v); }
  { let v = 0x47ec39u32; cpu.push(v); }
  cpu.push(0x462dec); f_00442884(cpu);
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
pub fn f_00462dfc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x462dfc); }
 let mut pc: u32 = 0x462dfc;
 loop { match pc {
 0x462dfc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  cpu.push(0x462e18); f_00453dac(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x463256; continue; }
  pc = 0x462e22; continue;
 }
 0x462e22 => {
  cpu.push(0x462e27); f_0042bfe0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x46324a; continue; }
  pc = 0x462e2f; continue;
 }
 0x462e2f => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x462e36); f_00460090(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x46323e; continue; }
  pc = 0x462e3e; continue;
 }
 0x462e3e => {
  cpu.push(0x462e43); f_0044dad8(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x462e4a); f_00449e20(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x462fef; continue; }
  pc = 0x462e52; continue;
 }
 0x462e52 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = 0xcu32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x453f80u32; cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x80d0u32; cpu.eax = v; }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x462e7d); f_0045c310(cpu);
  { cpu.sub32(cpu.edi, 0x9u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x462fd5; continue; }
  pc = 0x462e86; continue;
 }
 0x462e86 => {
  { let v: u32 = cpu.r32(0x47eba0u32.wrapping_add(cpu.edi.wrapping_mul(4))); cpu.eax = v; }
  cpu.poll(); pc = cpu.eax; continue;
 }
 0x462fd5 => {
  cpu.push(0x462fda); f_0045c584(cpu);
  cpu.push(0x462fdf); f_0045c664(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  cpu.push(0x462fea); f_0044a640(cpu);
  pc = 0x463232; continue;
 }
 0x462fef => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x462ff6); f_004529a0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x463001; continue; }
  pc = 0x462ffa; continue;
 }
 0x462ffa => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x463001); f_00452a18(cpu);
  pc = 0x463001; continue;
 }
 0x463001 => {
  { cpu.sub32(cpu.edi, 0x9u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x463203; continue; }
  pc = 0x46300a; continue;
 }
 0x46300a => {
  { let v: u32 = cpu.r32(0x47ebc8u32.wrapping_add(cpu.edi.wrapping_mul(4))); cpu.eax = v; }
  cpu.poll(); pc = cpu.eax; continue;
 }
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
 0x46323e => {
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
 0x46324a => {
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
 0x463256 => {
  { let v = 0xc5fu32; cpu.push(v); }
  { let v = 0x47ec39u32; cpu.push(v); }
  cpu.push(0x463265); f_00442884(cpu);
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
pub fn f_00462e8f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x462e8f); }
 let mut pc: u32 = 0x462e8f;
 loop { match pc {
 0x462e8f => {
  cpu.push(0x462e94); f_0045c584(cpu);
  cpu.push(0x462e99); f_0045c664(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x7u32; cpu.edx = v; }
  cpu.push(0x462ea5); f_0044a200(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x462eb1); f_0044a4c0(cpu);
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
pub fn f_00462eb6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x462eb6); }
 let mut pc: u32 = 0x462eb6;
 loop { match pc {
 0x462eb6 => {
  cpu.push(0x462ebb); f_0045c584(cpu);
  cpu.push(0x462ec0); f_0045c664(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x6u32; cpu.edx = v; }
  cpu.push(0x462ecc); f_0044a200(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x462ed8); f_0044a4c0(cpu);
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
pub fn f_00462edd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x462edd); }
 let mut pc: u32 = 0x462edd;
 loop { match pc {
 0x462edd => {
  cpu.push(0x462ee2); f_0045c584(cpu);
  cpu.push(0x462ee7); f_0045c664(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x5u32; cpu.edx = v; }
  cpu.push(0x462ef3); f_0044a200(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x462eff); f_0044a4c0(cpu);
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
pub fn f_00462f04(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x462f04); }
 let mut pc: u32 = 0x462f04;
 loop { match pc {
 0x462f04 => {
  cpu.push(0x462f09); f_0045c584(cpu);
  cpu.push(0x462f0e); f_0045c664(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x4u32; cpu.edx = v; }
  cpu.push(0x462f1a); f_0044a200(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x462f26); f_0044a4c0(cpu);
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
pub fn f_00462f2b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x462f2b); }
 let mut pc: u32 = 0x462f2b;
 loop { match pc {
 0x462f2b => {
  cpu.push(0x462f30); f_0045c584(cpu);
  cpu.push(0x462f35); f_0045c664(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x462f41); f_0044a200(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x462f4d); f_0044a4c0(cpu);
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
pub fn f_00462f52(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x462f52); }
 let mut pc: u32 = 0x462f52;
 loop { match pc {
 0x462f52 => {
  cpu.push(0x462f57); f_0045c584(cpu);
  cpu.push(0x462f5c); f_0045c664(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x462f65); f_0044a200(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x462f71); f_0044a4c0(cpu);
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
pub fn f_00462f76(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x462f76); }
 let mut pc: u32 = 0x462f76;
 loop { match pc {
 0x462f76 => {
  cpu.push(0x462f7b); f_0045c584(cpu);
  cpu.push(0x462f80); f_0045c664(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x2u32; cpu.edx = v; }
  cpu.push(0x462f8c); f_0044a200(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x462f98); f_0044a4c0(cpu);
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
pub fn f_00462f9d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x462f9d); }
 let mut pc: u32 = 0x462f9d;
 loop { match pc {
 0x462f9d => {
  cpu.push(0x462fa2); f_0045c584(cpu);
  cpu.push(0x462fa7); f_0045c664(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x3u32; cpu.edx = v; }
  cpu.push(0x462fb3); f_0044a200(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x462fbf); f_0044a4c0(cpu);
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
pub fn f_00462fc4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x462fc4); }
 let mut pc: u32 = 0x462fc4;
 loop { match pc {
 0x462fc4 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x462fd0); f_0044a4c0(cpu);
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
pub fn f_00463013(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x463013); }
 let mut pc: u32 = 0x463013;
 loop { match pc {
 0x463013 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x7u32; cpu.edx = v; }
  cpu.push(0x46301f); f_0044a200(cpu);
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x46303c; continue; }
  pc = 0x463027; continue;
 }
 0x463027 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x46303c; continue; }
  pc = 0x46302f; continue;
 }
 0x46302f => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x46303c); f_00452a5c(cpu);
  pc = 0x46303c; continue;
 }
 0x46303c => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x463048); f_0044a4c0(cpu);
  pc = 0x46322b; continue;
 }
 0x46322b => {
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
pub fn f_0046304d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x46304d); }
 let mut pc: u32 = 0x46304d;
 loop { match pc {
 0x46304d => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x6u32; cpu.edx = v; }
  cpu.push(0x463059); f_0044a200(cpu);
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x463076; continue; }
  pc = 0x463061; continue;
 }
 0x463061 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x463076; continue; }
  pc = 0x463069; continue;
 }
 0x463069 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x463076); f_00452a5c(cpu);
  pc = 0x463076; continue;
 }
 0x463076 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x463082); f_0044a4c0(cpu);
  pc = 0x46322b; continue;
 }
 0x46322b => {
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
pub fn f_00463087(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x463087); }
 let mut pc: u32 = 0x463087;
 loop { match pc {
 0x463087 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x5u32; cpu.edx = v; }
  cpu.push(0x463093); f_0044a200(cpu);
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x4630b0; continue; }
  pc = 0x46309b; continue;
 }
 0x46309b => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x4630b0; continue; }
  pc = 0x4630a3; continue;
 }
 0x4630a3 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x4630b0); f_00452a5c(cpu);
  pc = 0x4630b0; continue;
 }
 0x4630b0 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x4630bc); f_0044a4c0(cpu);
  pc = 0x46322b; continue;
 }
 0x46322b => {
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
