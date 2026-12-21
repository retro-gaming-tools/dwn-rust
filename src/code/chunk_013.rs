#![allow(warnings)]
use recomp_runtime::Cpu;
use super::*;

pub fn f_1100f5d4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100f5d4); }
 let mut pc: u32 = 0x1100f5d4;
 loop { match pc {
 0x1100f5d4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.esi | 0xffffffffu32; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.edi)), 0x84u8); }
  if !cpu.zf { pc = 0x1100f5ff; continue; }
  pc = 0x1100f5e8; continue;
 }
 0x1100f5e8 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  let t = cpu.r32(0x1cu32.wrapping_add(cpu.edx)); cpu.push(0x1100f5f7); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x1100f60c; continue; }
  pc = 0x1100f5ff; continue;
 }
 0x1100f5ff => {
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1100f609); f_11010bfc(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x1100f60c; continue;
 }
 0x1100f60c => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1100f614(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100f614); }
 let mut pc: u32 = 0x1100f614;
 loop { match pc {
 0x1100f614 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.edi)), 0x86u8); }
  if !cpu.zf { pc = 0x1100f64a; continue; }
  pc = 0x1100f628; continue;
 }
 0x1100f628 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1100f636); f_11010844(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.zf { pc = 0x1100f64a; continue; }
  pc = 0x1100f63d; continue;
 }
 0x1100f63d => {
  { let v = 0x4u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1100f647); f_11010bfc(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x1100f64a; continue;
 }
 0x1100f64a => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1100f654(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100f654); }
 let mut pc: u32 = 0x1100f654;
 loop { match pc {
 0x1100f654 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffdcu32); cpu.esp = v; }
  { let v: u32 = 0x11026a08u32; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  cpu.push(0x1100f669); f_11005728(cpu);
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x1100f67e; continue; }
  pc = 0x1100f66f; continue;
 }
 0x1100f66f => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1100f67a); f_11010974(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1100f67e; continue;
 }
 0x1100f67e => {
  { let v: u32 = 0x11026984u32; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = 0x11026990u32; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v = 0x3cu32; cpu.push(v); }
  cpu.push(0x1100f694); f_11018d04(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1100f6c7; continue; }
  pc = 0x1100f69c; continue;
 }
 0x1100f69c => {
  { let v: u16 = 0x14u16; cpu.w16(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1100f6af); f_1100b2ac(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax)).wrapping_sub(0x2u32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.eax), v); }
  { let v: u16 = 0x8u16; cpu.w16(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  pc = 0x1100f6ca; continue;
 }
 0x1100f6c7 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  pc = 0x1100f6ca; continue;
 }
 0x1100f6ca => {
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1100f6d1); f_11010a8c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = 0x2u32; cpu.w32(0x30u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1100f6fc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100f6fc); }
 let mut pc: u32 = 0x1100f6fc;
 loop { match pc {
 0x1100f6fc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffdcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = 0x11026a38u32; cpu.eax = v; }
  cpu.push(0x1100f715); f_11005728(cpu);
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x1100f72a; continue; }
  pc = 0x1100f71b; continue;
 }
 0x1100f71b => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1100f726); f_11010974(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1100f72a; continue;
 }
 0x1100f72a => {
  { let v: u32 = 0x11026984u32; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = 0x11026990u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v = 0x36u32; cpu.push(v); }
  cpu.push(0x1100f740); f_11018d04(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1100f775; continue; }
  pc = 0x1100f748; continue;
 }
 0x1100f748 => {
  { let v: u16 = 0x14u16; cpu.w16(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1100f75d); f_1100fe0c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax)).wrapping_sub(0x2u32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.eax), v); }
  { let v: u16 = 0x8u16; cpu.w16(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  pc = 0x1100f778; continue;
 }
 0x1100f775 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  pc = 0x1100f778; continue;
 }
 0x1100f778 => {
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1100f77f); f_11010a8c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = 0x2u32; cpu.w32(0x30u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1100f7ac(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100f7ac); }
 let mut pc: u32 = 0x1100f7ac;
 loop { match pc {
 0x1100f7ac => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100f7bb); f_1101043c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0x11026a64u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.ebx), v); }
  { let v = 0x204u32; cpu.push(v); }
  cpu.push(0x1100f7d2); f_11018d38(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1100f806; continue; }
  pc = 0x1100f7d9; continue;
 }
 0x1100f7d9 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0x204u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100f7e9); f_1101071c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100f7f7); f_110107b8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100f803); f_11010784(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  pc = 0x1100f806; continue;
 }
 0x1100f806 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1100f816(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100f816); }
 let mut pc: u32 = 0x1100f816;
 loop { match pc {
 0x1100f816 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add(((cpu.edx >> 8) as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)).wrapping_add(((cpu.edx >> 8) as u8)); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.sub8((cpu.eax as u8), 0x0u8); }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(8))), ((cpu.ecx >> 8) as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(8)), v); }
  { let v: u32 = cpu.adc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  if !cpu.cf { pc = 0x1100f8bc; continue; }
  pc = 0x1100f848; continue;
 }
 0x1100f848 => {
  { let v: u32 = cpu.imul2_32(cpu.r32(0x62u32.wrapping_add(cpu.edi).wrapping_add(cpu.fs_base)), 0x6675u32); cpu.ebp = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.r32(0x0u32.wrapping_add(cpu.edi))); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.eax))); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  f_1100f86c(cpu); return;
 }
 0x1100f8bc => {
  if cpu.zf { pc = 0x1100f8c6; continue; }
  pc = 0x1100f8be; continue;
 }
 0x1100f8be => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1100f966; continue;
 }
 0x1100f8c6 => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if cpu.zf { pc = 0x1100f8d4; continue; }
  pc = 0x1100f8cc; continue;
 }
 0x1100f8cc => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.r32(0x10u32.wrapping_add(cpu.ebx))); cpu.edi = v; }
  pc = 0x1100f8d6; continue;
 }
 0x1100f8d4 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x1100f8d6; continue;
 }
 0x1100f8d6 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1100f905; continue; }
  pc = 0x1100f8da; continue;
 }
 0x1100f8da => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  pc = 0x1100f8dd; continue;
 }
 0x1100f8dd => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.eax))); cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  if !cpu.sf { pc = 0x1100f8f2; continue; }
  pc = 0x1100f8e5; continue;
 }
 0x1100f8e5 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1100f901; continue;
 }
 0x1100f8f2 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1100f8fe); f_11008700(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1100f901; continue;
 }
 0x1100f901 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  if !cpu.zf { cpu.poll(); pc = 0x1100f8dd; continue; }
  pc = 0x1100f905; continue;
 }
 0x1100f905 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); }
  if cpu.zf { pc = 0x1100f931; continue; }
  pc = 0x1100f90b; continue;
 }
 0x1100f90b => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.eax))); cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  if !cpu.sf { pc = 0x1100f921; continue; }
  pc = 0x1100f913; continue;
 }
 0x1100f913 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1100f931; continue;
 }
 0x1100f921 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u8 = cpu.r8(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1100f92e); f_11008700(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1100f931; continue;
 }
 0x1100f931 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100f948); f_110107b8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100f954); f_11010784(cpu);
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.eax | 0xffffffffu32; cpu.eax = v; }
  { cpu.and8(cpu.r8(0x12u32.wrapping_add(cpu.edx)), 0x10u8); }
  if !cpu.zf { pc = 0x1100f966; continue; }
  pc = 0x1100f963; continue;
 }
 0x1100f963 => {
  { let v: u32 = cpu.add32(cpu.eax, 0x2u32); cpu.eax = v; }
  pc = 0x1100f966; continue;
 }
 0x1100f966 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1100f86c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100f86c); }
 let mut pc: u32 = 0x1100f86c;
 loop { match pc {
 0x1100f86c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.eax), v); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x1100f8a9; continue; }
  pc = 0x1100f880; continue;
 }
 0x1100f880 => {
  { let v: u32 = 0x11026a64u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  let t = cpu.r32(0x18u32.wrapping_add(cpu.edx)); cpu.push(0x1100f88e); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100f899); f_110106ac(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if cpu.zf { pc = 0x1100f8a9; continue; }
  pc = 0x1100f8a2; continue;
 }
 0x1100f8a2 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100f8a8); f_11018cd0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1100f8a9; continue;
 }
 0x1100f8a9 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1100f8ac(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100f8ac); }
 let mut pc: u32 = 0x1100f8ac;
 loop { match pc {
 0x1100f8ac => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x12u32.wrapping_add(cpu.eax)), 0x10u8); }
  if cpu.zf { pc = 0x1100f8c6; continue; }
  pc = 0x1100f8be; continue;
 }
 0x1100f8be => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1100f966; continue;
 }
 0x1100f8c6 => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if cpu.zf { pc = 0x1100f8d4; continue; }
  pc = 0x1100f8cc; continue;
 }
 0x1100f8cc => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.r32(0x10u32.wrapping_add(cpu.ebx))); cpu.edi = v; }
  pc = 0x1100f8d6; continue;
 }
 0x1100f8d4 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x1100f8d6; continue;
 }
 0x1100f8d6 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1100f905; continue; }
  pc = 0x1100f8da; continue;
 }
 0x1100f8da => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  pc = 0x1100f8dd; continue;
 }
 0x1100f8dd => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.eax))); cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  if !cpu.sf { pc = 0x1100f8f2; continue; }
  pc = 0x1100f8e5; continue;
 }
 0x1100f8e5 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1100f901; continue;
 }
 0x1100f8f2 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1100f8fe); f_11008700(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1100f901; continue;
 }
 0x1100f901 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  if !cpu.zf { cpu.poll(); pc = 0x1100f8dd; continue; }
  pc = 0x1100f905; continue;
 }
 0x1100f905 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); }
  if cpu.zf { pc = 0x1100f931; continue; }
  pc = 0x1100f90b; continue;
 }
 0x1100f90b => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.eax))); cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  if !cpu.sf { pc = 0x1100f921; continue; }
  pc = 0x1100f913; continue;
 }
 0x1100f913 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x1100f931; continue;
 }
 0x1100f921 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u8 = cpu.r8(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1100f92e); f_11008700(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1100f931; continue;
 }
 0x1100f931 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100f948); f_110107b8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100f954); f_11010784(cpu);
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.eax | 0xffffffffu32; cpu.eax = v; }
  { cpu.and8(cpu.r8(0x12u32.wrapping_add(cpu.edx)), 0x10u8); }
  if !cpu.zf { pc = 0x1100f966; continue; }
  pc = 0x1100f963; continue;
 }
 0x1100f963 => {
  { let v: u32 = cpu.add32(cpu.eax, 0x2u32); cpu.eax = v; }
  pc = 0x1100f966; continue;
 }
 0x1100f966 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1100f96c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100f96c); }
 let mut pc: u32 = 0x1100f96c;
 loop { match pc {
 0x1100f96c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1100f97f); f_11007e20(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1100f984(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100f984); }
 let mut pc: u32 = 0x1100f984;
 loop { match pc {
 0x1100f984 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if cpu.zf { pc = 0x1100f99e; continue; }
  pc = 0x1100f996; continue;
 }
 0x1100f996 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0x10u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  pc = 0x1100f9a0; continue;
 }
 0x1100f99e => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1100f9a0; continue;
 }
 0x1100f9a0 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1100f9ba; continue; }
  pc = 0x1100f9a4; continue;
 }
 0x1100f9a4 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0x20u32.wrapping_add(cpu.ebx))); }
  if (cpu.cf || cpu.zf) { pc = 0x1100f9b4; continue; }
  pc = 0x1100f9ac; continue;
 }
 0x1100f9ac => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.r32(0x20u32.wrapping_add(cpu.ebx))); cpu.ecx = v; }
  pc = 0x1100f9b6; continue;
 }
 0x1100f9b4 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x1100f9b6; continue;
 }
 0x1100f9b6 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x1100f9c9; continue; }
  pc = 0x1100f9ba; continue;
 }
 0x1100f9ba => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  let t = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.push(0x1100f9c0); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x1100f9c9; continue; }
  pc = 0x1100f9c4; continue;
 }
 0x1100f9c4 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1100fa39; continue;
 }
 0x1100f9c9 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x1100f9d1; continue; }
  pc = 0x1100f9cd; continue;
 }
 0x1100f9cd => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x1100f9e2; continue;
 }
 0x1100f9d1 => {
  { cpu.sub32(cpu.esi, 0x2u32); }
  if !cpu.zf { pc = 0x1100f9dd; continue; }
  pc = 0x1100f9d6; continue;
 }
 0x1100f9d6 => {
  { let v: u32 = 0x2u32; cpu.esi = v; }
  pc = 0x1100f9e2; continue;
 }
 0x1100f9dd => {
  { let v: u32 = 0x1u32; cpu.esi = v; }
  pc = 0x1100f9e2; continue;
 }
 0x1100f9e2 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1100f9f0); f_110066dc(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub16(cpu.r16(0x6u32.wrapping_add(cpu.ebx)), 0x0u16); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  if !cpu.zf { pc = 0x1100fa26; continue; }
  pc = 0x1100f9ff; continue;
 }
 0x1100f9ff => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x1100fa26; continue; }
  pc = 0x1100fa03; continue;
 }
 0x1100fa03 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.edi); cpu.eax = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.edi); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100fa11); f_110107b8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.edi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100fa23); f_11010784(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x1100fa26; continue;
 }
 0x1100fa26 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1100fa2f; continue; }
  pc = 0x1100fa2a; continue;
 }
 0x1100fa2a => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1100fa39; continue;
 }
 0x1100fa2f => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1100fa38); f_11006740(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1100fa39; continue;
 }
 0x1100fa39 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1100fa40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100fa40); }
 let mut pc: u32 = 0x1100fa40;
 loop { match pc {
 0x1100fa40 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if cpu.zf { pc = 0x1100fa57; continue; }
  pc = 0x1100fa4f; continue;
 }
 0x1100fa4f => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0x10u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  pc = 0x1100fa59; continue;
 }
 0x1100fa57 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1100fa59; continue;
 }
 0x1100fa59 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1100fa70; continue; }
  pc = 0x1100fa5d; continue;
 }
 0x1100fa5d => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  let t = cpu.r32(0x18u32.wrapping_add(cpu.edx)); cpu.push(0x1100fa65); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x1100fabc; continue; }
  pc = 0x1100fa6b; continue;
 }
 0x1100fa6b => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1100fad9; continue;
 }
 0x1100fa70 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0x20u32.wrapping_add(cpu.ebx))); }
  if (cpu.cf || cpu.zf) { pc = 0x1100fa80; continue; }
  pc = 0x1100fa78; continue;
 }
 0x1100fa78 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.r32(0x20u32.wrapping_add(cpu.ebx))); cpu.edi = v; }
  pc = 0x1100fa82; continue;
 }
 0x1100fa80 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x1100fa82; continue;
 }
 0x1100fa82 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1100fabc; continue; }
  pc = 0x1100fa86; continue;
 }
 0x1100fa86 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  pc = 0x1100fa89; continue;
 }
 0x1100fa89 => {
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as i8 as i32 as u32; cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1100fa97); f_11007e20(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { cpu.poll(); pc = 0x1100fa89; continue; }
  pc = 0x1100fa9f; continue;
 }
 0x1100fa9f => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100faaa); f_110107b8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100fab9); f_11010784(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x1100fabc; continue;
 }
 0x1100fabc => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1100fac9); f_110066dc(cpu);
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax | 0xffffffffu32; cpu.eax = v; }
  { cpu.and8(cpu.r8(0x12u32.wrapping_add(cpu.edx)), 0x10u8); }
  if !cpu.zf { pc = 0x1100fad9; continue; }
  pc = 0x1100fad8; continue;
 }
 0x1100fad8 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x1100fad9; continue;
 }
 0x1100fad9 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1100fae0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100fae0); }
 let mut pc: u32 = 0x1100fae0;
 loop { match pc {
 0x1100fae0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x20u32.wrapping_add(cpu.ebx))); }
  if (cpu.cf || cpu.zf) { pc = 0x1100faf9; continue; }
  pc = 0x1100faf1; continue;
 }
 0x1100faf1 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.r32(0x20u32.wrapping_add(cpu.ebx))); cpu.edx = v; }
  pc = 0x1100fafb; continue;
 }
 0x1100faf9 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x1100fafb; continue;
 }
 0x1100fafb => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x1100fb0a; continue; }
  pc = 0x1100faff; continue;
 }
 0x1100faff => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) as u32; cpu.eax = v; }
  pc = 0x1100fbdd; continue;
 }
 0x1100fb0a => {
  { cpu.sub16(cpu.r16(0x6u32.wrapping_add(cpu.ebx)), 0x0u16); }
  if !cpu.zf { pc = 0x1100fb8e; continue; }
  pc = 0x1100fb11; continue;
 }
 0x1100fb11 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if cpu.zf { pc = 0x1100fb8e; continue; }
  pc = 0x1100fb17; continue;
 }
 0x1100fb17 => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if cpu.zf { pc = 0x1100fb25; continue; }
  pc = 0x1100fb1d; continue;
 }
 0x1100fb1d => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.r32(0x10u32.wrapping_add(cpu.ebx))); cpu.edx = v; }
  pc = 0x1100fb27; continue;
 }
 0x1100fb25 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x1100fb27; continue;
 }
 0x1100fb27 => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x1100fb41; continue; }
  pc = 0x1100fb2b; continue;
 }
 0x1100fb2b => {
  { let v = 0xffffffffu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  let t = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.push(0x1100fb33); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x1100fb41; continue; }
  pc = 0x1100fb39; continue;
 }
 0x1100fb39 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1100fbdd; continue;
 }
 0x1100fb41 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0x8u32.wrapping_add(cpu.edx))); cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  if cpu.sf { pc = 0x1100fb55; continue; }
  pc = 0x1100fb49; continue;
 }
 0x1100fb49 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) as u32; cpu.esi = v; }
  pc = 0x1100fb61; continue;
 }
 0x1100fb55 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1100fb5e); f_11006a50(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x1100fb61; continue;
 }
 0x1100fb61 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x4u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = 0x5u32.wrapping_add(cpu.edi); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x4u32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100fb78); f_11010784(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.edi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100fb89); f_110107b8(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x1100fbdb; continue;
 }
 0x1100fb8e => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0x8u32.wrapping_add(cpu.eax))); cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  if cpu.sf { pc = 0x1100fba2; continue; }
  pc = 0x1100fb96; continue;
 }
 0x1100fb96 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)) as u32; cpu.esi = v; }
  pc = 0x1100fbae; continue;
 }
 0x1100fba2 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1100fbab); f_11006a50(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x1100fbae; continue;
 }
 0x1100fbae => {
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if !cpu.zf { pc = 0x1100fbc4; continue; }
  pc = 0x1100fbb3; continue;
 }
 0x1100fbb3 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100fbbf); f_11010784(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  pc = 0x1100fbdb; continue;
 }
 0x1100fbc4 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0x2du32.wrapping_add(cpu.ebx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x2cu32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100fbd8); f_11010784(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  pc = 0x1100fbdb; continue;
 }
 0x1100fbdb => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x1100fbdd; continue;
 }
 0x1100fbdd => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1100fbe4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100fbe4); }
 let mut pc: u32 = 0x1100fbe4;
 loop { match pc {
 0x1100fbe4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100fbf2); f_11010974(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0x11026aa4u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x40u32.wrapping_add(cpu.ebx); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1100fc06); f_1100f7ac(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100fc10); f_11010a8c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1100fc22(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100fc22); }
 let mut pc: u32 = 0x1100fc22;
 loop { match pc {
 0x1100fc22 => {
  cpu.unimplemented(0x1100fc22, "Outsb");
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add(((cpu.edx >> 8) as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)).wrapping_add(((cpu.edx >> 8) as u8)); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.sub8((cpu.eax as u8), 0x0u8); }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1))).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x0u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.sub8(((cpu.eax >> 8) as u8), 0x0u8); }
  { let v: u32 = cpu.adc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  if !cpu.cf { pc = 0x1100fcc8; continue; }
  pc = 0x1100fc54; continue;
 }
 0x1100fc54 => {
  { let v: u32 = cpu.imul2_32(cpu.r32(0x73u32.wrapping_add(cpu.edi).wrapping_add(cpu.fs_base)), 0x61657274u32); cpu.ebp = v; }
  cpu.unimplemented(0x1100fc5c, "Insd");
  { let v: u8 = (cpu.ebx as u8).wrapping_add((cpu.eax as u8)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { cpu.pop(); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.eax))); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.push(0x2b); }
  { cpu.cf = false; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0xffffff8bu32.wrapping_add(cpu.ebp)).wrapping_add((cpu.edx as u8)); cpu.w8(0xffffff8bu32.wrapping_add(cpu.ebp), v); }
  cpu.unimplemented(0x1100fc82, "In");
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.eax), v); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x1100fcc0; continue; }
  pc = 0x1100fc94; continue;
 }
 0x1100fc94 => {
  { let v: u32 = 0x11026aa4u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = 0x40u32.wrapping_add(cpu.ebx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1100fca5); f_1100f86c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100fcb0); f_110109c8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if cpu.zf { pc = 0x1100fcc0; continue; }
  pc = 0x1100fcb9; continue;
 }
 0x1100fcb9 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100fcbf); f_11018cd0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1100fcc0; continue;
 }
 0x1100fcc0 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1100fcc8 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100fcd1); f_1101043c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0x11026ab4u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x2cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.xor32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x32u32.wrapping_add(cpu.ebx), v); }
  { let v: u16 = 0x1u16; cpu.w16(0x30u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1100fc80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100fc80); }
 let mut pc: u32 = 0x1100fc80;
 loop { match pc {
 0x1100fc80 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.eax), v); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x1100fcc0; continue; }
  pc = 0x1100fc94; continue;
 }
 0x1100fc94 => {
  { let v: u32 = 0x11026aa4u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = 0x40u32.wrapping_add(cpu.ebx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1100fca5); f_1100f86c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100fcb0); f_110109c8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if cpu.zf { pc = 0x1100fcc0; continue; }
  pc = 0x1100fcb9; continue;
 }
 0x1100fcb9 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100fcbf); f_11018cd0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1100fcc0; continue;
 }
 0x1100fcc0 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1100fcc4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100fcc4); }
 let mut pc: u32 = 0x1100fcc4;
 loop { match pc {
 0x1100fcc4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100fcd1); f_1101043c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0x11026ab4u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x2cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.xor32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x32u32.wrapping_add(cpu.ebx), v); }
  { let v: u16 = 0x1u16; cpu.w16(0x30u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1100fcfc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100fcfc); }
 let mut pc: u32 = 0x1100fcfc;
 loop { match pc {
 0x1100fcfc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100fd09); f_1101043c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0x11026ab4u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.xor32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x2cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x32u32.wrapping_add(cpu.ebx), v); }
  { let v: u16 = 0x1u16; cpu.w16(0x30u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1100fd38(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100fd38); }
 let mut pc: u32 = 0x1100fd38;
 loop { match pc {
 0x1100fd38 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100fd4a); f_1101043c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0x11026ab4u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { cpu.sub32(cpu.edi, 0x10u32); }
  if (cpu.sf == cpu.of) { pc = 0x1100fd5b; continue; }
  pc = 0x1100fd56; continue;
 }
 0x1100fd56 => {
  { let v: u32 = 0x10u32; cpu.edi = v; }
  pc = 0x1100fd5b; continue;
 }
 0x1100fd5b => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1100fd61); f_11018d38(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.edi.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100fd70); f_1101071c(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x2cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x32u32.wrapping_add(cpu.ebx), v); }
  { let v: u16 = 0x1u16; cpu.w16(0x30u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1100fd9c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100fd9c); }
 let mut pc: u32 = 0x1100fd9c;
 loop { match pc {
 0x1100fd9c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100fda9); f_1101043c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0x11026ab4u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100fdc2); f_1100ff1c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1100fdd4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100fdd4); }
 let mut pc: u32 = 0x1100fdd4;
 loop { match pc {
 0x1100fdd4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100fde1); f_1101043c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0x11026ab4u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100fdfa); f_1100ff1c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1100fe0c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100fe0c); }
 let mut pc: u32 = 0x1100fe0c;
 loop { match pc {
 0x1100fe0c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100fe19); f_1101043c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0x11026ab4u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100fe32); f_1100ff1c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1100fe44(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100fe44); }
 let mut pc: u32 = 0x1100fe44;
 loop { match pc {
 0x1100fe44 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x32u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if cpu.zf { pc = 0x1100fe58; continue; }
  pc = 0x1100fe53; continue;
 }
 0x1100fe53 => {
  { let v: u32 = cpu.r32(0x32u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  pc = 0x1100fe5d; continue;
 }
 0x1100fe58 => {
  { let v: u32 = 0x10u32; cpu.edi = v; }
  pc = 0x1100fe5d; continue;
 }
 0x1100fe5d => {
  { cpu.sub32(cpu.r32(0x28u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if cpu.zf { pc = 0x1100fe6c; continue; }
  pc = 0x1100fe63; continue;
 }
 0x1100fe63 => {
  { let v = cpu.edi; cpu.push(v); }
  let t = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.push(0x1100fe67); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x1100fe75; continue;
 }
 0x1100fe6c => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1100fe72); f_11018d38(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x1100fe75; continue;
 }
 0x1100fe75 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x1100fe7e; continue; }
  pc = 0x1100fe79; continue;
 }
 0x1100fe79 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1100fe9a; continue;
 }
 0x1100fe7e => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x32u32.wrapping_add(cpu.ebx), v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100fe8f); f_1101071c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x1100fe9a; continue;
 }
 0x1100fe9a => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1100fea0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100fea0); }
 let mut pc: u32 = 0x1100fea0;
 loop { match pc {
 0x1100fea0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.eax), v); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x1100fef6; continue; }
  pc = 0x1100feb4; continue;
 }
 0x1100feb4 => {
  { let v: u32 = 0x11026ab4u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u16 = cpu.r16(0x30u32.wrapping_add(cpu.ebx)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.edx & 0x3u32; cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  if !cpu.zf { pc = 0x1100fede; continue; }
  pc = 0x1100fec4; continue;
 }
 0x1100fec4 => {
  { cpu.sub32(cpu.r32(0x2cu32.wrapping_add(cpu.ebx)), 0x0u32); }
  if cpu.zf { pc = 0x1100fed4; continue; }
  pc = 0x1100feca; continue;
 }
 0x1100feca => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x2cu32.wrapping_add(cpu.ebx)); cpu.push(0x1100fed1); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1100fede; continue;
 }
 0x1100fed4 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1100fedd); f_11018ce0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1100fede; continue;
 }
 0x1100fede => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100fee6); f_110106ac(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if cpu.zf { pc = 0x1100fef6; continue; }
  pc = 0x1100feef; continue;
 }
 0x1100feef => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100fef5); f_11018cd0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1100fef6; continue;
 }
 0x1100fef6 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1100fefc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100fefc); }
 let mut pc: u32 = 0x1100fefc;
 loop { match pc {
 0x1100fefc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x30u32.wrapping_add(cpu.eax)), 0x1u8); }
  if cpu.zf { pc = 0x1100ff1a; continue; }
  pc = 0x1100ff08; continue;
 }
 0x1100ff08 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1100ff15; continue; }
  pc = 0x1100ff0e; continue;
 }
 0x1100ff0e => {
  { let v: u16 = cpu.or16(cpu.r16(0x30u32.wrapping_add(cpu.eax)), 0x2u16); cpu.w16(0x30u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1100ff15 => {
  { let v: u16 = cpu.and16(cpu.r16(0x30u32.wrapping_add(cpu.eax)), 0xfffdu16); cpu.w16(0x30u32.wrapping_add(cpu.eax), v); }
  pc = 0x1100ff1a; continue;
 }
 0x1100ff1a => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1100ff1c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100ff1c); }
 let mut pc: u32 = 0x1100ff1c;
 loop { match pc {
 0x1100ff1c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u16 = 0x0u16; cpu.w16(0x30u32.wrapping_add(cpu.ebx), v); }
  if !cpu.zf { pc = 0x1100ff40; continue; }
  pc = 0x1100ff35; continue;
 }
 0x1100ff35 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1100ff3b); f_11002f40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x1100ff4e; continue;
 }
 0x1100ff40 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.sf == cpu.of) { pc = 0x1100ff4e; continue; }
  pc = 0x1100ff44; continue;
 }
 0x1100ff44 => {
  { let v: u16 = cpu.r16(0x30u32.wrapping_add(cpu.ebx)) | 0x4u16; cpu.w16(0x30u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0x7fffffffu32; cpu.edi = v; }
  pc = 0x1100ff4e; continue;
 }
 0x1100ff4e => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100ff5b); f_1101071c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1100ff92; continue; }
  pc = 0x1100ff64; continue;
 }
 0x1100ff64 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100ff72); f_110107b8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x14u32.wrapping_add(cpu.ebp))); }
  if !cpu.cf { pc = 0x1100ff81; continue; }
  pc = 0x1100ff7d; continue;
 }
 0x1100ff7d => {
  { let v: u32 = cpu.edi.wrapping_add(cpu.esi); cpu.edi = v; }
  pc = 0x1100ff84; continue;
 }
 0x1100ff81 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x1100ff84; continue;
 }
 0x1100ff84 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100ff8d); f_11010784(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x1100ffa1; continue;
 }
 0x1100ff92 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100ff9e); f_11010784(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x1100ffa1; continue;
 }
 0x1100ffa1 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.xor32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x28u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x2cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1100ffb0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100ffb0); }
 let mut pc: u32 = 0x1100ffb0;
 loop { match pc {
 0x1100ffb0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffe8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u16 = cpu.r16(0x30u32.wrapping_add(cpu.ebx)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.eax & 0x3u32; cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x1100ffea; continue; }
  pc = 0x1100ffc6; continue;
 }
 0x1100ffc6 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if !cpu.zf { pc = 0x1100ffd3; continue; }
  pc = 0x1100ffcc; continue;
 }
 0x1100ffcc => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  let t = cpu.r32(0x30u32.wrapping_add(cpu.edx)); cpu.push(0x1100ffd2); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1100ffd3; continue;
 }
 0x1100ffd3 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if !cpu.zf { pc = 0x1100ffea; continue; }
  pc = 0x1100ffd9; continue;
 }
 0x1100ffd9 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100ffe7); f_110107b8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x1100ffea; continue;
 }
 0x1100ffea => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if cpu.zf { pc = 0x110100f9; continue; }
  pc = 0x1100fff4; continue;
 }
 0x1100fff4 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0x18u32.wrapping_add(cpu.ebx))); }
  if cpu.cf { pc = 0x110100c4; continue; }
  pc = 0x11010000; continue;
 }
 0x11010000 => {
  { let v: u16 = cpu.r16(0x30u32.wrapping_add(cpu.ebx)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { pc = 0x110100c4; continue; }
  pc = 0x1101000e; continue;
 }
 0x1101000e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11010027); f_11018d38(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x11010036; continue; }
  pc = 0x1101002e; continue;
 }
 0x1101002e => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x110100fc; continue;
 }
 0x11010036 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11010041); f_11002b2c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.edi); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = (!cpu.zf) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11010075; continue; }
  pc = 0x11010060; continue;
 }
 0x11010060 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.edi); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11010075; continue;
 }
 0x11010075 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11010087); f_1101071c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11010095); f_110107b8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebx)).wrapping_add(cpu.eax); cpu.w32(0x14u32.wrapping_add(cpu.ebx), v); }
  { cpu.sub32(cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x110100bd; continue; }
  pc = 0x110100a4; continue;
 }
 0x110100a4 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.esi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110100ba); f_11010784(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x110100bd; continue;
 }
 0x110100bd => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110100c3); f_11018ce0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x110100c4; continue;
 }
 0x110100c4 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.edi); }
  if (cpu.cf || cpu.zf) { pc = 0x110100f9; continue; }
  pc = 0x110100ce; continue;
 }
 0x110100ce => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0x18u32.wrapping_add(cpu.ebx))); }
  if cpu.cf { pc = 0x110100e8; continue; }
  pc = 0x110100d6; continue;
 }
 0x110100d6 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  let t = cpu.r32(0x18u32.wrapping_add(cpu.ecx)); cpu.push(0x110100e3); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x110100fc; continue;
 }
 0x110100e8 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x14u32.wrapping_add(cpu.ebx))); cpu.w32(0x14u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.and32(cpu.eax, 0xffu32); cpu.eax = v; }
  pc = 0x110100fc; continue;
 }
 0x110100f9 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x110100fc; continue;
 }
 0x110100fc => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11010104(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11010104); }
 let mut pc: u32 = 0x11010104;
 loop { match pc {
 0x11010104 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11010117; continue; }
  pc = 0x11010113; continue;
 }
 0x11010113 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11010117 => {
  { cpu.sub32(cpu.edx, 0x4u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1101011f; continue; }
  pc = 0x1101011c; continue;
 }
 0x1101011c => {
  { let v: u32 = cpu.edx; cpu.w32(0x32u32.wrapping_add(cpu.eax), v); }
  pc = 0x1101011f; continue;
 }
 0x1101011f => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11010124(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11010124); }
 let mut pc: u32 = 0x11010124;
 loop { match pc {
 0x11010124 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi | 0xffffffffu32; cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), 0x2u32); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  if !cpu.zf { pc = 0x11010153; continue; }
  pc = 0x1101013a; continue;
 }
 0x1101013a => {
  { cpu.and8(cpu.r8(0x30u32.wrapping_add(cpu.ebx)), 0x4u8); }
  if !cpu.zf { pc = 0x11010144; continue; }
  pc = 0x11010140; continue;
 }
 0x11010140 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11010149; continue; }
  pc = 0x11010144; continue;
 }
 0x11010144 => {
  { let v: u32 = cpu.esi | 0xffffffffu32; cpu.esi = v; }
  pc = 0x1101015b; continue;
 }
 0x11010149 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.r32(0x8u32.wrapping_add(cpu.ebx))); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.edi); cpu.esi = v; }
  pc = 0x1101015b; continue;
 }
 0x11010153 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x1101015b; continue; }
  pc = 0x11010159; continue;
 }
 0x11010159 => {
  { let v: u32 = cpu.edi; cpu.esi = v; }
  pc = 0x1101015b; continue;
 }
 0x1101015b => {
  { cpu.and8(cpu.r8(0x14u32.wrapping_add(cpu.ebp)), 0x1u8); }
  if cpu.zf { pc = 0x110101d9; continue; }
  pc = 0x11010161; continue;
 }
 0x11010161 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), 0x1u32); }
  if !cpu.zf { pc = 0x11010189; continue; }
  pc = 0x11010167; continue;
 }
 0x11010167 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11010177; continue; }
  pc = 0x1101016e; continue;
 }
 0x1101016e => {
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.r32(0x8u32.wrapping_add(cpu.ebx))); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.edi); cpu.esi = v; }
  pc = 0x11010189; continue;
 }
 0x11010177 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11010187; continue; }
  pc = 0x1101017e; continue;
 }
 0x1101017e => {
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.r32(0x8u32.wrapping_add(cpu.ebx))); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.edi); cpu.esi = v; }
  pc = 0x11010189; continue;
 }
 0x11010187 => {
  { let v: u32 = cpu.edi; cpu.esi = v; }
  pc = 0x11010189; continue;
 }
 0x11010189 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x11010197; continue; }
  pc = 0x1101018d; continue;
 }
 0x1101018d => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0x8u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1101019c; continue; }
  pc = 0x11010197; continue;
 }
 0x11010197 => {
  { let v: u32 = cpu.esi | 0xffffffffu32; cpu.esi = v; }
  pc = 0x110101d9; continue;
 }
 0x1101019c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x110101b1; continue; }
  pc = 0x110101a8; continue;
 }
 0x110101a8 => {
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (cpu.cf || cpu.zf) { pc = 0x110101b1; continue; }
  pc = 0x110101ac; continue;
 }
 0x110101ac => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x110101b3; continue;
 }
 0x110101b1 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  pc = 0x110101b3; continue;
 }
 0x110101b3 => {
  { cpu.sub32(cpu.r32(0x24u32.wrapping_add(cpu.ebx)), 0x0u32); }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  if cpu.zf { pc = 0x110101c5; continue; }
  pc = 0x110101bb; continue;
 }
 0x110101bb => {
  { cpu.sub32(cpu.eax, cpu.r32(0x24u32.wrapping_add(cpu.ebx))); }
  if !cpu.cf { pc = 0x110101c5; continue; }
  pc = 0x110101c0; continue;
 }
 0x110101c0 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x110101c7; continue;
 }
 0x110101c5 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  pc = 0x110101c7; continue;
 }
 0x110101c7 => {
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110101d6); f_11010784(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x110101d9; continue;
 }
 0x110101d9 => {
  { cpu.and8(cpu.r8(0x14u32.wrapping_add(cpu.ebp)), 0x2u8); }
  if cpu.zf { pc = 0x1101023f; continue; }
  pc = 0x110101df; continue;
 }
 0x110101df => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), 0x1u32); }
  if !cpu.zf { pc = 0x11010207; continue; }
  pc = 0x110101e5; continue;
 }
 0x110101e5 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110101f5; continue; }
  pc = 0x110101ec; continue;
 }
 0x110101ec => {
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.r32(0x8u32.wrapping_add(cpu.ebx))); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.edi); cpu.esi = v; }
  pc = 0x11010207; continue;
 }
 0x110101f5 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11010205; continue; }
  pc = 0x110101fc; continue;
 }
 0x110101fc => {
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.r32(0x8u32.wrapping_add(cpu.ebx))); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.edi); cpu.esi = v; }
  pc = 0x11010207; continue;
 }
 0x11010205 => {
  { let v: u32 = cpu.edi; cpu.esi = v; }
  pc = 0x11010207; continue;
 }
 0x11010207 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x11010215; continue; }
  pc = 0x1101020b; continue;
 }
 0x1101020b => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0x8u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1101021a; continue; }
  pc = 0x11010215; continue;
 }
 0x11010215 => {
  { let v: u32 = cpu.or32(cpu.esi, 0xffffffffu32); cpu.esi = v; }
  pc = 0x1101023f; continue;
 }
 0x1101021a => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x1101022f; continue; }
  pc = 0x11010226; continue;
 }
 0x11010226 => {
  { cpu.sub32(cpu.edx, cpu.eax); }
  if (cpu.cf || cpu.zf) { pc = 0x1101022f; continue; }
  pc = 0x1101022a; continue;
 }
 0x1101022a => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x11010232; continue;
 }
 0x1101022f => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x11010232; continue;
 }
 0x11010232 => {
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1101023c); f_110107b8(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x1101023f; continue;
 }
 0x1101023f => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11010248(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11010248); }
 let mut pc: u32 = 0x11010248;
 loop { match pc {
 0x11010248 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11010257); f_1100fefc(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11010260(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11010260); }
 let mut pc: u32 = 0x11010260;
 loop { match pc {
 0x11010260 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11010268(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11010268); }
 let mut pc: u32 = 0x11010268;
 loop { match pc {
 0x11010268 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x24u32.wrapping_add(cpu.ebx))); }
  if !cpu.cf { pc = 0x11010280; continue; }
  pc = 0x11010277; continue;
 }
 0x11010277 => {
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11010280 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if cpu.zf { pc = 0x110102e3; continue; }
  pc = 0x11010286; continue;
 }
 0x11010286 => {
  { cpu.sub16(cpu.r16(0x6u32.wrapping_add(cpu.ebx)), 0x0u16); }
  if !cpu.zf { pc = 0x110102e3; continue; }
  pc = 0x1101028d; continue;
 }
 0x1101028d => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x10u32.wrapping_add(cpu.ebx))); }
  if (cpu.cf || cpu.zf) { pc = 0x110102e3; continue; }
  pc = 0x11010295; continue;
 }
 0x11010295 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110102a1; continue; }
  pc = 0x1101029c; continue;
 }
 0x1101029c => {
  { cpu.sub32(cpu.eax, cpu.r32(0x10u32.wrapping_add(cpu.ebx))); }
  if !cpu.cf { pc = 0x110102c0; continue; }
  pc = 0x110102a1; continue;
 }
 0x110102a1 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110102b3); f_11010784(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110102c0 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if (cpu.cf || cpu.zf) { pc = 0x110102e3; continue; }
  pc = 0x110102ca; continue;
 }
 0x110102ca => {
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110102d6); f_11010784(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110102e3 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110102ec(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110102ec); }
 let mut pc: u32 = 0x110102ec;
 loop { match pc {
 0x110102ec => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  if !cpu.zf { pc = 0x11010306; continue; }
  pc = 0x110102fa; continue;
 }
 0x110102fa => {
  { let v: u32 = 0x3eu32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11010305); f_11010974(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11010306; continue;
 }
 0x11010306 => {
  { let v: u32 = 0x11026af4u32; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0x11026b00u32; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebx); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1101032a); f_1100fe0c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11010336); f_11010a8c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11010349(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11010349); }
 let mut pc: u32 = 0x11010349;
 loop { match pc {
 0x11010349 => {
  { let v: u32 = cpu.add32(cpu.r32(0x4u32.wrapping_add(cpu.esp)), 0xffffffc2u32); cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  f_110103a4(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11010354(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11010354); }
 let mut pc: u32 = 0x11010354;
 loop { match pc {
 0x11010354 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  if !cpu.zf { pc = 0x1101036e; continue; }
  pc = 0x11010362; continue;
 }
 0x11010362 => {
  { let v: u32 = 0x3eu32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1101036d); f_11010974(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1101036e; continue;
 }
 0x1101036e => {
  { let v: u32 = 0x11026af4u32; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0x11026b00u32; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebx); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11010386); f_1100fcc4(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11010390); f_11010a8c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110103a4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110103a4); }
 let mut pc: u32 = 0x110103a4;
 loop { match pc {
 0x110103a4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.eax), v); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x110103fe; continue; }
  pc = 0x110103bc; continue;
 }
 0x110103bc => {
  { let v: u32 = 0x11026af4u32; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { let v: u32 = 0x11026b00u32; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110103d6); f_1100fea0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.esi, 0x2u32); }
  if cpu.zf { pc = 0x110103ef; continue; }
  pc = 0x110103e1; continue;
 }
 0x110103e1 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x3eu32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110103ec); f_110109c8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110103ef; continue;
 }
 0x110103ef => {
  { cpu.and32(cpu.esi, 0x1u32); }
  if cpu.zf { pc = 0x110103fe; continue; }
  pc = 0x110103f7; continue;
 }
 0x110103f7 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110103fd); f_11018cd0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x110103fe; continue;
 }
 0x110103fe => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11010404(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11010404); }
 let mut pc: u32 = 0x11010404;
 loop { match pc {
 0x11010404 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = 0x400u32; cpu.push(v); }
  cpu.push(0x11010415); f_11018d38(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11010420; continue; }
  pc = 0x1101041a; continue;
 }
 0x1101041a => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11010420 => {
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.add32(cpu.eax, 0x400u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u16 = 0x1u16; cpu.w16(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1101043c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1101043c); }
 let mut pc: u32 = 0x1101043c;
 loop { match pc {
 0x1101043c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x11026b10u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u16 = 0x0u16; cpu.w16(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u16 = 0x0u16; cpu.w16(0x6u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.xor32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11010488(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11010488); }
 let mut pc: u32 = 0x11010488;
 loop { match pc {
 0x11010488 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = 0x11026b10u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u16 = 0x0u16; cpu.w16(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u16 = 0x0u16; cpu.w16(0x6u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110104b1; continue; }
  pc = 0x110104ad; continue;
 }
 0x110104ad => {
  { let v: u32 = cpu.ecx.wrapping_add(cpu.edx); cpu.ecx = v; }
  pc = 0x110104b3; continue;
 }
 0x110104b1 => {
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  pc = 0x110104b3; continue;
 }
 0x110104b3 => {
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110104e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110104e0); }
 let mut pc: u32 = 0x110104e0;
 loop { match pc {
 0x110104e0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffb0u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = 0xffffffb0u32.wrapping_add(cpu.ebp); cpu.esi = v; }
  { let v: u32 = cpu.r16(0x6u32.wrapping_add(cpu.ebx)) as i16 as i32 as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0x4u32.wrapping_add(cpu.ebx)) as i16 as i32 as u32; cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x11026b44u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11010503); f_11007a94(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1101050c); f_11002f40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x11010516); f_11005c84(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11026b5eu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1101052c); f_11007a94(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11010535); f_11002f40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x1101053f); f_11005c84(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11026b76u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11010559); f_11007a94(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11010562); f_11002f40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x1101056c); f_11005c84(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11026b9cu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11010586); f_11007a94(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1101058f); f_11002f40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x11010599); f_11005c84(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110105a4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110105a4); }
 let mut pc: u32 = 0x110105a4;
 loop { match pc {
 0x110105a4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.push(0x110105b1); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x110105ba; continue; }
  pc = 0x110105b5; continue;
 }
 0x110105b5 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x110105c1; continue;
 }
 0x110105ba => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x110105c1; continue;
 }
 0x110105c1 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110105c4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110105c4); }
 let mut pc: u32 = 0x110105c4;
 loop { match pc {
 0x110105c4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x20u32.wrapping_add(cpu.ebx))); }
  if (cpu.cf || cpu.zf) { pc = 0x110105e1; continue; }
  pc = 0x110105d9; continue;
 }
 0x110105d9 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.r32(0x20u32.wrapping_add(cpu.ebx))); cpu.esi = v; }
  pc = 0x110105e3; continue;
 }
 0x110105e1 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x110105e3; continue;
 }
 0x110105e3 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11010605; continue; }
  pc = 0x110105e7; continue;
 }
 0x110105e7 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110105f2); f_11002b2c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)).wrapping_add(cpu.eax); cpu.w32(0x20u32.wrapping_add(cpu.ebx), v); }
  pc = 0x11010605; continue;
 }
 0x110105fe => {
  { let v: u8 = cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x11010605; continue;
 }
 0x11010605 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x10u32.wrapping_add(cpu.ebp))); }
  if (cpu.sf == cpu.of) { pc = 0x11010631; continue; }
  pc = 0x1101060a; continue;
 }
 0x1101060a => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x24u32.wrapping_add(cpu.ebx))); }
  if cpu.cf { pc = 0x11010621; continue; }
  pc = 0x11010612; continue;
 }
 0x11010612 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.push(0x11010618); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x11010621; continue; }
  pc = 0x1101061c; continue;
 }
 0x1101061c => {
  { let v: u32 = cpu.or32(cpu.edx, 0xffffffffu32); cpu.edx = v; }
  pc = 0x1101062b; continue;
 }
 0x11010621 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x20u32.wrapping_add(cpu.ebx))); cpu.w32(0x20u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  pc = 0x1101062b; continue;
 }
 0x1101062b => {
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x110105fe; continue; }
  pc = 0x11010631; continue;
 }
 0x11010631 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1101063c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1101063c); }
 let mut pc: u32 = 0x1101063c;
 loop { match pc {
 0x1101063c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.eax); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1101066a; continue; }
  pc = 0x11010651; continue;
 }
 0x11010651 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1101065c); f_11002b2c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)).wrapping_add(cpu.esi); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebx)).wrapping_add(cpu.eax); cpu.w32(0x14u32.wrapping_add(cpu.ebx), v); }
  pc = 0x1101066a; continue;
 }
 0x11010669 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x1101066a; continue;
 }
 0x1101066a => {
  { cpu.sub32(cpu.esi, cpu.r32(0x10u32.wrapping_add(cpu.ebp))); }
  if !cpu.cf { pc = 0x110106a3; continue; }
  pc = 0x1101066f; continue;
 }
 0x1101066f => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edx)) as i8 as i32 as u32; cpu.edi = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x18u32.wrapping_add(cpu.ebx))); }
  if cpu.cf { pc = 0x11010692; continue; }
  pc = 0x11010680; continue;
 }
 0x11010680 => {
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = (cpu.edx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  let t = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.push(0x1101068d); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x110106a0; continue;
 }
 0x11010692 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x14u32.wrapping_add(cpu.ebx))); cpu.w32(0x14u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.edx as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x110106a0; continue;
 }
 0x110106a0 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { cpu.poll(); pc = 0x11010669; continue; }
  pc = 0x110106a3; continue;
 }
 0x110106a3 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110106ac(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110106ac); }
 let mut pc: u32 = 0x110106ac;
 loop { match pc {
 0x110106ac => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.eax), v); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x110106e4; continue; }
  pc = 0x110106c0; continue;
 }
 0x110106c0 => {
  { let v: u32 = 0x11026b10u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { cpu.sub16(cpu.r16(0x4u32.wrapping_add(cpu.ebx)), 0x0u16); }
  if cpu.zf { pc = 0x110106d7; continue; }
  pc = 0x110106cd; continue;
 }
 0x110106cd => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110106d6); f_11018ce0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x110106d7; continue;
 }
 0x110106d7 => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if cpu.zf { pc = 0x110106e4; continue; }
  pc = 0x110106dd; continue;
 }
 0x110106dd => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110106e3); f_11018cd0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x110106e4; continue;
 }
 0x110106e4 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110106e8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110106e8); }
 let mut pc: u32 = 0x110106e8;
 loop { match pc {
 0x110106e8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110106f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110106f0); }
 let mut pc: u32 = 0x110106f0;
 loop { match pc {
 0x110106f0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110106f8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110106f8); }
 let mut pc: u32 = 0x110106f8;
 loop { match pc {
 0x110106f8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11010711); f_1101071c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1101071c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1101071c); }
 let mut pc: u32 = 0x1101071c;
 loop { match pc {
 0x1101071c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.sub16(cpu.r16(0x4u32.wrapping_add(cpu.ebx)), 0x0u16); }
  if cpu.zf { pc = 0x11010747; continue; }
  pc = 0x11010732; continue;
 }
 0x11010732 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if cpu.zf { pc = 0x11010747; continue; }
  pc = 0x11010738; continue;
 }
 0x11010738 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x8u32.wrapping_add(cpu.ebx))); }
  if cpu.zf { pc = 0x11010747; continue; }
  pc = 0x1101073d; continue;
 }
 0x1101073d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11010746); f_11018ce0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11010747; continue;
 }
 0x11010747 => {
  { let v: u32 = cpu.esi; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11010756; continue; }
  pc = 0x1101074e; continue;
 }
 0x1101074e => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x11010756; continue; }
  pc = 0x11010752; continue;
 }
 0x11010752 => {
  { cpu.sub32(cpu.esi, cpu.edi); }
  if (cpu.cf || cpu.zf) { pc = 0x11010758; continue; }
  pc = 0x11010756; continue;
 }
 0x11010756 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  pc = 0x11010758; continue;
 }
 0x11010758 => {
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u8 = (cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x1u32; cpu.eax = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x6u32.wrapping_add(cpu.ebx), v); }
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11010771; continue; }
  pc = 0x1101076d; continue;
 }
 0x1101076d => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x11010775; continue; }
  pc = 0x11010771; continue;
 }
 0x11010771 => {
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  pc = 0x1101077a; continue;
 }
 0x11010775 => {
  { let v: u32 = 0x1u32; cpu.edx = v; }
  pc = 0x1101077a; continue;
 }
 0x1101077a => {
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11010784(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11010784); }
 let mut pc: u32 = 0x11010784;
 loop { match pc {
 0x11010784 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1101079c; continue; }
  pc = 0x11010798; continue;
 }
 0x11010798 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x1101079e; continue; }
  pc = 0x1101079c; continue;
 }
 0x1101079c => {
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x1101079e; continue;
 }
 0x1101079e => {
  { let v: u32 = cpu.esi; cpu.w32(0x1cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.edx), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110107b0; continue; }
  pc = 0x110107a8; continue;
 }
 0x110107a8 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110107b0; continue; }
  pc = 0x110107ac; continue;
 }
 0x110107ac => {
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if (cpu.cf || cpu.zf) { pc = 0x110107b2; continue; }
  pc = 0x110107b0; continue;
 }
 0x110107b0 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  pc = 0x110107b2; continue;
 }
 0x110107b2 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110107b8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110107b8); }
 let mut pc: u32 = 0x110107b8;
 loop { match pc {
 0x110107b8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.eax), v); }
  if cpu.zf { pc = 0x110107d6; continue; }
  pc = 0x110107ce; continue;
 }
 0x110107ce => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110107d6; continue; }
  pc = 0x110107d2; continue;
 }
 0x110107d2 => {
  { cpu.sub32(cpu.edx, cpu.ecx); }
  if (cpu.cf || cpu.zf) { pc = 0x110107d8; continue; }
  pc = 0x110107d6; continue;
 }
 0x110107d6 => {
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  pc = 0x110107d8; continue;
 }
 0x110107d8 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110107e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110107e0); }
 let mut pc: u32 = 0x110107e0;
 loop { match pc {
 0x110107e0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.edx); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ecx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1101080e; continue; }
  pc = 0x110107fa; continue;
 }
 0x110107fa => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11010802); f_11002b2c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.r32(0x20u32.wrapping_add(cpu.ebx)), cpu.eax); cpu.w32(0x20u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x11010819; continue;
 }
 0x1101080e => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.push(0x11010816); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x11010819; continue;
 }
 0x11010819 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11010820(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11010820); }
 let mut pc: u32 = 0x11010820;
 loop { match pc {
 0x11010820 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11010828(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11010828); }
 let mut pc: u32 = 0x11010828;
 loop { match pc {
 0x11010828 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  let t = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.push(0x1101083e); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11010844(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11010844); }
 let mut pc: u32 = 0x11010844;
 loop { match pc {
 0x11010844 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.edx); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if cpu.cf { pc = 0x11010875; continue; }
  pc = 0x11010861; continue;
 }
 0x11010861 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11010869); f_11002b2c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.r32(0x14u32.wrapping_add(cpu.ebx)), cpu.eax); cpu.w32(0x14u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x11010880; continue;
 }
 0x11010875 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  let t = cpu.r32(0x14u32.wrapping_add(cpu.edx)); cpu.push(0x1101087d); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x11010880; continue;
 }
 0x11010880 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11010888(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11010888); }
 let mut pc: u32 = 0x11010888;
 loop { match pc {
 0x11010888 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.esi.wrapping_mul(1)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110108a4); f_1101071c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x14u32.wrapping_add(cpu.ebp))); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110108b4); f_110107b8(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110108c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110108c0); }
 let mut pc: u32 = 0x110108c0;
 loop { match pc {
 0x110108c0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x20u32.wrapping_add(cpu.eax))); }
  if (cpu.cf || cpu.zf) { pc = 0x110108d8; continue; }
  pc = 0x110108d0; continue;
 }
 0x110108d0 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.r32(0x20u32.wrapping_add(cpu.eax))); cpu.ecx = v; }
  pc = 0x110108da; continue;
 }
 0x110108d8 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x110108da; continue;
 }
 0x110108da => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x110108f2; continue; }
  pc = 0x110108de; continue;
 }
 0x110108de => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.eax)), 0x0u32); }
  if cpu.zf { pc = 0x110108ec; continue; }
  pc = 0x110108e4; continue;
 }
 0x110108e4 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.r32(0x10u32.wrapping_add(cpu.eax))); cpu.ecx = v; }
  pc = 0x110108ee; continue;
 }
 0x110108ec => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x110108ee; continue;
 }
 0x110108ee => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x110108f3; continue; }
  pc = 0x110108f2; continue;
 }
 0x110108f2 => {
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  pc = 0x110108f3; continue;
 }
 0x110108f3 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110108f8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110108f8); }
 let mut pc: u32 = 0x110108f8;
 loop { match pc {
 0x110108f8 => {
  { cpu.sub32(cpu.r32(0x11026c10u32), 0x1fu32); }
  if (cpu.sf != cpu.of) { pc = 0x11010904; continue; }
  pc = 0x11010901; continue;
 }
 0x11010901 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11010904 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x11026c10u32)); cpu.w32(0x11026c10u32, v); }
  { let v: u32 = cpu.r32(0x11026c10u32); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, (cpu.ecx & 0xff)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11010918(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11010918); }
 let mut pc: u32 = 0x11010918;
 loop { match pc {
 0x11010918 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if !cpu.cf { pc = 0x1101092e; continue; }
  pc = 0x11010928; continue;
 }
 0x11010928 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1101092e => {
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11010938(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11010938); }
 let mut pc: u32 = 0x11010938;
 loop { match pc {
 0x11010938 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx & 0xffu32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x80u32; cpu.ecx = v; }
  { let v: u32 = cpu.edx | cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xffffff00u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx | cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx & 0xffffff00u32; cpu.edx = v; }
  { let v: u32 = cpu.or32(cpu.edx, cpu.r32(0xcu32.wrapping_add(cpu.eax))); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x14u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11010974(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11010974); }
 let mut pc: u32 = 0x11010974;
 loop { match pc {
 0x11010974 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.xor32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x11026bd0u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x38u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x30u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11010998(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11010998); }
 let mut pc: u32 = 0x11010998;
 loop { match pc {
 0x11010998 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = 0x11026bd0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x38u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110109b4); f_11010a8c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110109c8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110109c8); }
 let mut pc: u32 = 0x110109c8;
 loop { match pc {
 0x110109c8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffdcu32); cpu.esp = v; }
  { let v: u32 = 0x11026be4u32; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  cpu.push(0x110109dc); f_11005728(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.edx), v); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x11010a53; continue; }
  pc = 0x110109ea; continue;
 }
 0x110109ea => {
  { let v: u32 = 0x11026bd0u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110109fe; continue; }
  pc = 0x110109f7; continue;
 }
 0x110109f7 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110109fd); f_11018ce0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x110109fe; continue;
 }
 0x110109fe => {
  { cpu.sub32(cpu.r32(0x30u32.wrapping_add(cpu.ebx)), 0x2u32); }
  if !cpu.zf { pc = 0x11010a46; continue; }
  pc = 0x11010a04; continue;
 }
 0x11010a04 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11010a41; continue; }
  pc = 0x11010a10; continue;
 }
 0x11010a10 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11010a1b); f_110058eb(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx)).wrapping_add(cpu.eax); cpu.w32(0xfffffffcu32.wrapping_add(cpu.edx), v); }
  { let v: u16 = 0x14u16; cpu.w16(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.push(0x11010a38); cpu.call(t);
  { let v: u16 = 0x8u16; cpu.w16(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x11010a41; continue;
 }
 0x11010a41 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  pc = 0x11010a46; continue;
 }
 0x11010a46 => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if cpu.zf { pc = 0x11010a53; continue; }
  pc = 0x11010a4c; continue;
 }
 0x11010a4c => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11010a52); f_11018cd0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11010a53; continue;
 }
 0x11010a53 => {
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11010a64(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11010a64); }
 let mut pc: u32 = 0x11010a64;
 loop { match pc {
 0x11010a64 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.and8((cpu.edx as u8), 0x1u8); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.eax), v); }
  if cpu.zf { pc = 0x11010a81; continue; }
  pc = 0x11010a78; continue;
 }
 0x11010a78 => {
  { let v: u32 = cpu.or32(cpu.r32(0x10u32.wrapping_add(cpu.eax)), 0x100u32); cpu.w32(0x10u32.wrapping_add(cpu.eax), v); }
  pc = 0x11010a88; continue;
 }
 0x11010a81 => {
  { let v: u32 = cpu.and32(cpu.r32(0x10u32.wrapping_add(cpu.eax)), 0xfffffeffu32); cpu.w32(0x10u32.wrapping_add(cpu.eax), v); }
  pc = 0x11010a88; continue;
 }
 0x11010a88 => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11010a8c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11010a8c); }
 let mut pc: u32 = 0x11010a8c;
 loop { match pc {
 0x11010a8c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x3cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = 0x100u32; cpu.w32(0x10u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x1u32; cpu.w32(0x18u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x6u32; cpu.w32(0x1cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u32 = 0x20u32; cpu.w32(0x24u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x1u32; cpu.w32(0x30u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11010ad4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11010ad4); }
 let mut pc: u32 = 0x11010ad4;
 loop { match pc {
 0x11010ad4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.sub32(cpu.ebx, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x11010aec; continue; }
  pc = 0x11010ae4; continue;
 }
 0x11010ae4 => {
  { cpu.sub32(cpu.ebx, cpu.r32(0x11026c14u32)); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11010af3; continue; }
  pc = 0x11010aec; continue;
 }
 0x11010aec => {
  { let v: u32 = 0x11026c18u32; cpu.eax = v; }
  pc = 0x11010b19; continue;
 }
 0x11010af3 => {
  { cpu.sub32(cpu.ebx, cpu.r32(0x3cu32.wrapping_add(cpu.esi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11010b02; continue; }
  pc = 0x11010af8; continue;
 }
 0x11010af8 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11010aff); f_11010f60(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x11010b02; continue;
 }
 0x11010b02 => {
  { cpu.sub32(cpu.ebx, cpu.r32(0x3cu32.wrapping_add(cpu.esi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11010b0e; continue; }
  pc = 0x11010b07; continue;
 }
 0x11010b07 => {
  { let v: u32 = 0x11026c18u32; cpu.eax = v; }
  pc = 0x11010b19; continue;
 }
 0x11010b0e => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x38u32.wrapping_add(cpu.esi))); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0xfffffffcu32); cpu.eax = v; }
  pc = 0x11010b19; continue;
 }
 0x11010b19 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11010b20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11010b20); }
 let mut pc: u32 = 0x11010b20;
 loop { match pc {
 0x11010b20 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.sub32(cpu.ebx, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x11010b38; continue; }
  pc = 0x11010b30; continue;
 }
 0x11010b30 => {
  { cpu.sub32(cpu.ebx, cpu.r32(0x11026c14u32)); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11010b3f; continue; }
  pc = 0x11010b38; continue;
 }
 0x11010b38 => {
  { let v: u32 = 0x11026c1cu32; cpu.eax = v; }
  pc = 0x11010b65; continue;
 }
 0x11010b3f => {
  { cpu.sub32(cpu.ebx, cpu.r32(0x3cu32.wrapping_add(cpu.esi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11010b4e; continue; }
  pc = 0x11010b44; continue;
 }
 0x11010b44 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11010b4b); f_11010f60(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x11010b4e; continue;
 }
 0x11010b4e => {
  { cpu.sub32(cpu.ebx, cpu.r32(0x3cu32.wrapping_add(cpu.esi))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11010b5a; continue; }
  pc = 0x11010b53; continue;
 }
 0x11010b53 => {
  { let v: u32 = 0x11026c1cu32; cpu.eax = v; }
  pc = 0x11010b65; continue;
 }
 0x11010b5a => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x38u32.wrapping_add(cpu.esi))); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0xfffffffcu32); cpu.eax = v; }
  pc = 0x11010b65; continue;
 }
 0x11010b65 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11010b6c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11010b6c); }
 let mut pc: u32 = 0x11010b6c;
 loop { match pc {
 0x11010b6c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11026c08u32); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.edx); }
  if cpu.zf { pc = 0x11010b88; continue; }
  pc = 0x11010b83; continue;
 }
 0x11010b83 => {
  { let v: u32 = !cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)) & cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.eax), v); }
  pc = 0x11010b88; continue;
 }
 0x11010b88 => {
  { let v: u32 = cpu.r32(0x11026c04u32); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.edx); }
  if cpu.zf { pc = 0x11010b97; continue; }
  pc = 0x11010b92; continue;
 }
 0x11010b92 => {
  { let v: u32 = !cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)) & cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.eax), v); }
  pc = 0x11010b97; continue;
 }
 0x11010b97 => {
  { let v: u32 = cpu.r32(0x11026c0cu32); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.edx); }
  if cpu.zf { pc = 0x11010ba6; continue; }
  pc = 0x11010ba1; continue;
 }
 0x11010ba1 => {
  { let v: u32 = !cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)) & cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.eax), v); }
  pc = 0x11010ba6; continue;
 }
 0x11010ba6 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)) | cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.eax), v); }
  { cpu.and8(cpu.r8(0x18u32.wrapping_add(cpu.eax)), 0x1u8); }
  if cpu.zf { pc = 0x11010bb8; continue; }
  pc = 0x11010baf; continue;
 }
 0x11010baf => {
  { let v: u32 = cpu.or32(cpu.r32(0x10u32.wrapping_add(cpu.eax)), 0x100u32); cpu.w32(0x10u32.wrapping_add(cpu.eax), v); }
  pc = 0x11010bbf; continue;
 }
 0x11010bb8 => {
  { let v: u32 = cpu.and32(cpu.r32(0x10u32.wrapping_add(cpu.eax)), 0xfffffeffu32); cpu.w32(0x10u32.wrapping_add(cpu.eax), v); }
  pc = 0x11010bbf; continue;
 }
 0x11010bbf => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11010bc4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11010bc4); }
 let mut pc: u32 = 0x11010bc4;
 loop { match pc {
 0x11010bc4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { let v: u32 = !cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)) & cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx & cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)) | cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.eax), v); }
  { cpu.and8(cpu.r8(0x18u32.wrapping_add(cpu.eax)), 0x1u8); }
  if cpu.zf { pc = 0x11010bed; continue; }
  pc = 0x11010be4; continue;
 }
 0x11010be4 => {
  { let v: u32 = cpu.or32(cpu.r32(0x10u32.wrapping_add(cpu.eax)), 0x100u32); cpu.w32(0x10u32.wrapping_add(cpu.eax), v); }
  pc = 0x11010bf4; continue;
 }
 0x11010bed => {
  { let v: u32 = cpu.and32(cpu.r32(0x10u32.wrapping_add(cpu.eax)), 0xfffffeffu32); cpu.w32(0x10u32.wrapping_add(cpu.eax), v); }
  pc = 0x11010bf4; continue;
 }
 0x11010bf4 => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11010bfc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11010bfc); }
 let mut pc: u32 = 0x11010bfc;
 loop { match pc {
 0x11010bfc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xffu32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)) | cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xfffffcffu32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)) | cpu.ecx; cpu.w32(0x10u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx & 0xfffffdffu32; cpu.edx = v; }
  { let v: u32 = cpu.or32(cpu.r32(0x14u32.wrapping_add(cpu.eax)), cpu.edx); cpu.w32(0x14u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11010c28(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11010c28); }
 let mut pc: u32 = 0x11010c28;
 loop { match pc {
 0x11010c28 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx & 0x100u32; cpu.edx = v; }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11010c4a; continue; }
  pc = 0x11010c3d; continue;
 }
 0x11010c3d => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)) | 0x100u32; cpu.w32(0x10u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)) | 0x1u32; cpu.w32(0x18u32.wrapping_add(cpu.eax), v); }
  pc = 0x11010c55; continue;
 }
 0x11010c4a => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)) & 0xfffffeffu32; cpu.w32(0x10u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)) & 0xfffffffeu32; cpu.w32(0x18u32.wrapping_add(cpu.eax), v); }
  pc = 0x11010c55; continue;
 }
 0x11010c55 => {
  { cpu.and32(cpu.edx, cpu.edx); }
  { let v: u8 = (!cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.and32(cpu.eax, 0x1u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11010c60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11010c60); }
 let mut pc: u32 = 0x11010c60;
 loop { match pc {
 0x11010c60 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffc8u32); cpu.esp = v; }
  { let v: u32 = 0x11026c82u32; cpu.eax = v; }
  cpu.push(0x11010c70); f_11005728(cpu);
  { cpu.sub16(cpu.r16(0x11026c20u32), 0x0u16); }
  if cpu.zf { pc = 0x11010c8b; continue; }
  pc = 0x11010c7a; continue;
 }
 0x11010c7a => {
  { let v: u32 = cpu.r32(0xffffffc8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  pc = 0x11010ecf; continue;
 }
 0x11010c8b => {
  { let v: u16 = 0x1u16; cpu.w16(0x11026c20u32, v); }
  { let v: u32 = cpu.r32(0x1102adecu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  let t = cpu.r32(0x24u32.wrapping_add(cpu.edx)); cpu.push(0x11010ca3); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x1102ae38u32; cpu.push(v); }
  cpu.push(0x11010cae); f_1100edc4(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x1102aec8u32; cpu.push(v); }
  cpu.push(0x11010cb9); f_1100edc4(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1102adecu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11010cfd; continue; }
  pc = 0x11010ccc; continue;
 }
 0x11010ccc => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11010cd7); f_110058eb(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ecx), v); }
  { let v: u16 = 0x14u16; cpu.w16(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.push(0x11010cf4); cpu.call(t);
  { let v: u16 = 0x8u16; cpu.w16(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x11010cfd; continue;
 }
 0x11010cfd => {
  { let v: u32 = cpu.r32(0x1102ae38u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11010d40; continue; }
  pc = 0x11010d0f; continue;
 }
 0x11010d0f => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11010d1a); f_110058eb(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ecx), v); }
  { let v: u16 = 0x2cu16; cpu.w16(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.push(0x11010d37); cpu.call(t);
  { let v: u16 = 0x20u16; cpu.w16(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x11010d40; continue;
 }
 0x11010d40 => {
  { let v: u32 = cpu.r32(0x1102aec8u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11010d83; continue; }
  pc = 0x11010d52; continue;
 }
 0x11010d52 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11010d5d); f_110058eb(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx)).wrapping_add(cpu.eax); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ecx), v); }
  { let v: u16 = 0x44u16; cpu.w16(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.push(0x11010d7a); cpu.call(t);
  { let v: u16 = 0x38u16; cpu.w16(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x11010d83; continue;
 }
 0x11010d83 => {
  { let v = 0x2eu32; cpu.push(v); }
  cpu.push(0x11010d8a); f_11018d04(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11010dbf; continue; }
  pc = 0x11010d92; continue;
 }
 0x11010d92 => {
  { let v: u16 = 0x5cu16; cpu.w16(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v = 0x110258bcu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11010da6); f_1100f7ac(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx)).wrapping_sub(0x2u32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ecx), v); }
  { let v: u16 = 0x50u16; cpu.w16(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x11010dc2; continue;
 }
 0x11010dbf => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x11010dc2; continue;
 }
 0x11010dc2 => {
  { let v: u32 = cpu.eax; cpu.w32(0x1102af10u32, v); }
  { let v = 0x2eu32; cpu.push(v); }
  cpu.push(0x11010dce); f_11018d04(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11010e03; continue; }
  pc = 0x11010dd6; continue;
 }
 0x11010dd6 => {
  { let v: u16 = 0x74u16; cpu.w16(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v = 0x110258d4u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11010dea); f_1100f7ac(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx)).wrapping_sub(0x2u32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ecx), v); }
  { let v: u16 = 0x68u16; cpu.w16(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x11010e06; continue;
 }
 0x11010e03 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x11010e06; continue;
 }
 0x11010e06 => {
  { let v: u32 = cpu.eax; cpu.w32(0x1102af14u32, v); }
  { let v = 0x2eu32; cpu.push(v); }
  cpu.push(0x11010e12); f_11018d04(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11010e47; continue; }
  pc = 0x11010e1a; continue;
 }
 0x11010e1a => {
  { let v: u16 = 0x8cu16; cpu.w16(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v = 0x110258ecu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11010e2e); f_1100f7ac(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx)).wrapping_sub(0x2u32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ecx), v); }
  { let v: u16 = 0x80u16; cpu.w16(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x11010e4a; continue;
 }
 0x11010e47 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x11010e4a; continue;
 }
 0x11010e4a => {
  { let v: u32 = cpu.eax; cpu.w32(0x1102af18u32, v); }
  { let v: u32 = cpu.r32(0x1102af10u32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x1102adecu32; cpu.push(v); }
  cpu.push(0x11010e60); f_1100cb68(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x1102af14u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x1102ae38u32; cpu.push(v); }
  cpu.push(0x11010e74); f_1100eb90(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x1102af18u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1102ae80u32; cpu.push(v); }
  cpu.push(0x11010e87); f_1100eb90(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x1102af18u32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x1102aec8u32; cpu.push(v); }
  cpu.push(0x11010e9b); f_1100eb90(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x2000u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1102ae38u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11010eaf); f_11010b6c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x2000u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1102aec8u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11010ec2); f_11010b6c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffc8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  pc = 0x11010ecf; continue;
 }
 0x11010ecf => {
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11010ed3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11010ed3); }
 let mut pc: u32 = 0x11010ed3;
 loop { match pc {
 0x11010ed3 => {
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x0u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  {  }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1))).wrapping_add((cpu.ecx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { cpu.push(0x2b); }
  { cpu.cf = false; }
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), (cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.cf { pc = 0x11010f55; continue; }
  pc = 0x11010ee1; continue;
 }
 0x11010ee1 => {
  { let v: u32 = cpu.imul2_32(cpu.r32(0x62u32.wrapping_add(cpu.edi).wrapping_add(cpu.fs_base)), 0x2a206675u32); cpu.ebp = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0xffffff8bu32.wrapping_add(cpu.ebp)).wrapping_add((cpu.edx as u8)); cpu.w8(0xffffff8bu32.wrapping_add(cpu.ebp), v); }
  cpu.unimplemented(0x11010eee, "In");
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11010f06; continue; }
  pc = 0x11010eff; continue;
 }
 0x11010eff => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11010f05); f_1100edc4(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11010f06; continue;
 }
 0x11010f06 => {
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x11010f1d; continue; }
  pc = 0x11010f0d; continue;
 }
 0x11010f0d => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)) | 0x200u32; cpu.w32(0x10u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.or32(cpu.r32(0x14u32.wrapping_add(cpu.ebx)), 0x200u32); cpu.w32(0x14u32.wrapping_add(cpu.ebx), v); }
  pc = 0x11010f2b; continue;
 }
 0x11010f1d => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)) & 0xfffffdffu32; cpu.w32(0x10u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.and32(cpu.r32(0x14u32.wrapping_add(cpu.ebx)), 0xfffffdffu32); cpu.w32(0x14u32.wrapping_add(cpu.ebx), v); }
  pc = 0x11010f2b; continue;
 }
 0x11010f2b => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11010f55 => {
  { cpu.pushad(); }
  { let v: u8 = cpu.adc8(((cpu.ebx >> 8) as u8), ((cpu.ebx >> 8) as u8)); cpu.ebx = (cpu.ebx & 0xffff00ff) | ((v as u32) << 8); }
  cpu.call(0x11010f58); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11010eec(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11010eec); }
 let mut pc: u32 = 0x11010eec;
 loop { match pc {
 0x11010eec => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11010f06; continue; }
  pc = 0x11010eff; continue;
 }
 0x11010eff => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11010f05); f_1100edc4(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11010f06; continue;
 }
 0x11010f06 => {
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x11010f1d; continue; }
  pc = 0x11010f0d; continue;
 }
 0x11010f0d => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)) | 0x200u32; cpu.w32(0x10u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.or32(cpu.r32(0x14u32.wrapping_add(cpu.ebx)), 0x200u32); cpu.w32(0x14u32.wrapping_add(cpu.ebx), v); }
  pc = 0x11010f2b; continue;
 }
 0x11010f1d => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebx)) & 0xfffffdffu32; cpu.w32(0x10u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.and32(cpu.r32(0x14u32.wrapping_add(cpu.ebx)), 0xfffffdffu32); cpu.w32(0x14u32.wrapping_add(cpu.ebx), v); }
  pc = 0x11010f2b; continue;
 }
 0x11010f2b => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11010f34(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11010f34); }
 let mut pc: u32 = 0x11010f34;
 loop { match pc {
 0x11010f34 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)) & cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.eax), v); }
  { cpu.and8(cpu.r8(0x18u32.wrapping_add(cpu.eax)), 0x1u8); }
  if cpu.zf { pc = 0x11010f54; continue; }
  pc = 0x11010f4b; continue;
 }
 0x11010f4b => {
  { let v: u32 = cpu.or32(cpu.r32(0x10u32.wrapping_add(cpu.eax)), 0x100u32); cpu.w32(0x10u32.wrapping_add(cpu.eax), v); }
  pc = 0x11010f5b; continue;
 }
 0x11010f54 => {
  { let v: u32 = cpu.and32(cpu.r32(0x10u32.wrapping_add(cpu.eax)), 0xfffffeffu32); cpu.w32(0x10u32.wrapping_add(cpu.eax), v); }
  pc = 0x11010f5b; continue;
 }
 0x11010f5b => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11010f60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11010f60); }
 let mut pc: u32 = 0x11010f60;
 loop { match pc {
 0x11010f60 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11010f77); f_11018d38(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11010fb5; continue; }
  pc = 0x11010f7e; continue;
 }
 0x11010f7e => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11010fa0; continue; }
  pc = 0x11010f85; continue;
 }
 0x11010f85 => {
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11010f93); f_11002b2c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11010f9f); f_11018ce0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11010fa0; continue;
 }
 0x11010fa0 => {
  { let v: u32 = cpu.esi; cpu.w32(0x38u32.wrapping_add(cpu.ebx), v); }
  pc = 0x11010fa3; continue;
 }
 0x11010fa3 => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x3cu32.wrapping_add(cpu.ebx))); cpu.w32(0x3cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { cpu.sub32(cpu.edi, cpu.ecx); }
  if (!cpu.zf && cpu.sf == cpu.of) { cpu.poll(); pc = 0x11010fa3; continue; }
  pc = 0x11010fb5; continue;
 }
 0x11010fb5 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11010fbc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11010fbc); }
 let mut pc: u32 = 0x11010fbc;
 loop { match pc {
 0x11010fbc => {
  { let v: u32 = cpu.inc32(cpu.r32(0x11026c14u32)); cpu.w32(0x11026c14u32, v); }
  { let v: u32 = cpu.r32(0x11026c14u32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11010fc8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11010fc8); }
 let mut pc: u32 = 0x11010fc8;
 loop { match pc {
 0x11010fc8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  let t = cpu.r32(0x28u32.wrapping_add(cpu.edx)); cpu.push(0x11010fd8); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11010fe0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11010fe0); }
 let mut pc: u32 = 0x11010fe0;
 loop { match pc {
 0x11010fe0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  let t = cpu.r32(0x2cu32.wrapping_add(cpu.edx)); cpu.push(0x11010ff0); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11010ff8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11010ff8); }
 let mut pc: u32 = 0x11010ff8;
 loop { match pc {
 0x11010ff8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11011000(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11011000); }
 let mut pc: u32 = 0x11011000;
 loop { match pc {
 0x11011000 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1101100e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1101100e); }
 let mut pc: u32 = 0x1101100e;
 loop { match pc {
 0x1101100e => {
  { let v = cpu.edi; cpu.push(v); }
  pc = 0x1101100f; continue;
 }
 0x1101100f => {
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if !cpu.zf { pc = 0x11011072; continue; }
  pc = 0x11011013; continue;
 }
 0x11011013 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u16 = cpu.inc16(cpu.r16(0x0u32.wrapping_add(cpu.ebx))); cpu.w16(0x0u32.wrapping_add(cpu.ebx), v); }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x1101106d; continue; }
  pc = 0x1101101e; continue;
 }
 0x1101101e => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0xfeu8); }
  if !cpu.zf { pc = 0x11011035; continue; }
  pc = 0x1101102a; continue;
 }
 0x1101102a => {
  { let v: u32 = cpu.edi.wrapping_add(cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp))); cpu.edi = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x1101102f; continue;
 }
 0x1101102f => {
  { cpu.sub8((cpu.eax as u8), 0x0u8); }
  if cpu.zf { cpu.poll(); pc = 0x1101100f; continue; }
  pc = 0x11011033; continue;
 }
 0x11011033 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11011035 => {
  { cpu.and8(((cpu.eax >> 8) as u8), 0x2u8); }
  if cpu.zf { pc = 0x1101104b; continue; }
  pc = 0x1101103a; continue;
 }
 0x1101103a => {
  { cpu.and8(((cpu.ecx >> 8) as u8), 0x4u8); }
  if cpu.zf { pc = 0x1101104b; continue; }
  pc = 0x1101103f; continue;
 }
 0x1101103f => {
  { cpu.and8((cpu.edx as u8), 0x2u8); }
  if !cpu.zf { pc = 0x1101104b; continue; }
  pc = 0x11011044; continue;
 }
 0x11011044 => {
  cpu.push(0x11011049); f_11011092(cpu);
  if !cpu.cf { pc = 0x11011077; continue; }
  pc = 0x1101104b; continue;
 }
 0x1101104b => {
  { cpu.and8(((cpu.eax >> 8) as u8), 0x4u8); }
  if cpu.zf { pc = 0x1101105c; continue; }
  pc = 0x11011050; continue;
 }
 0x11011050 => {
  { cpu.and8((cpu.edx as u8), 0x4u8); }
  if !cpu.zf { pc = 0x1101105c; continue; }
  pc = 0x11011055; continue;
 }
 0x11011055 => {
  cpu.push(0x1101105a); f_11011132(cpu);
  if !cpu.cf { pc = 0x11011086; continue; }
  pc = 0x1101105c; continue;
 }
 0x1101105c => {
  { cpu.and8(((cpu.eax >> 8) as u8), 0x8u8); }
  if cpu.zf { cpu.poll(); pc = 0x1101102a; continue; }
  pc = 0x11011061; continue;
 }
 0x11011061 => {
  cpu.push(0x11011066); f_110110e5(cpu);
  if !cpu.cf { cpu.poll(); pc = 0x1101102f; continue; }
  pc = 0x11011068; continue;
 }
 0x11011068 => {
  { let v: u8 = ((cpu.eax >> 8) as u8) ^ 0x8u8; cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  cpu.poll(); pc = 0x1101102a; continue;
 }
 0x1101106d => {
  { let v: u8 = cpu.or8((cpu.edx as u8), 0x80u8); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  cpu.poll(); pc = 0x11011033; continue;
 }
 0x11011072 => {
  { cpu.and8((cpu.edx as u8), 0x2u8); }
  if cpu.zf { pc = 0x11011081; continue; }
  pc = 0x11011077; continue;
 }
 0x11011077 => {
  cpu.push(0x1101107c); f_11011173(cpu);
  if !cpu.cf { cpu.poll(); pc = 0x1101101e; continue; }
  pc = 0x1101107e; continue;
 }
 0x1101107e => {
  { let v: u8 = (cpu.edx as u8) ^ 0x2u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  pc = 0x11011081; continue;
 }
 0x11011081 => {
  { cpu.and8((cpu.edx as u8), 0x4u8); }
  if cpu.zf { cpu.poll(); pc = 0x11011013; continue; }
  pc = 0x11011086; continue;
 }
 0x11011086 => {
  cpu.push(0x1101108b); f_11011187(cpu);
  if !cpu.cf { cpu.poll(); pc = 0x1101102f; continue; }
  pc = 0x1101108d; continue;
 }
 0x1101108d => {
  { let v: u8 = (cpu.edx as u8) ^ 0x4u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  cpu.poll(); pc = 0x11011013; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11011092(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11011092); }
 let mut pc: u32 = 0x11011092;
 loop { match pc {
 0x11011092 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11027718u32); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x19cu32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  pc = 0x110110a4; continue;
 }
 0x110110a4 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ebx.wrapping_mul(1))), 0x0u8); }
  if cpu.zf { pc = 0x110110dd; continue; }
  pc = 0x110110aa; continue;
 }
 0x110110aa => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ebx.wrapping_mul(1))) as u32; cpu.ecx = v; }
  pc = 0x110110ae; continue;
 }
 0x110110ae => {
  { cpu.sub8(cpu.r8(0x1u32.wrapping_add(cpu.edi).wrapping_add(cpu.ebx.wrapping_mul(1))), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x110110c0; continue; }
  pc = 0x110110b4; continue;
 }
 0x110110b4 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(1))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.ecx, 0x0u32); }
  if cpu.zf { pc = 0x110110c7; continue; }
  pc = 0x110110be; continue;
 }
 0x110110be => {
  cpu.poll(); pc = 0x110110ae; continue;
 }
 0x110110c0 => {
  { let v: u32 = cpu.edi.wrapping_add(0x16u32); cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  cpu.poll(); pc = 0x110110a4; continue;
 }
 0x110110c7 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edi)) as u32; cpu.ecx = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.ecx); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0xcu32); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x2u32.wrapping_add(cpu.ebx), v); }
  { let v: u16 = cpu.dec16(cpu.r16(0x0u32.wrapping_add(cpu.ebx))); cpu.w16(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.or8((cpu.edx as u8), 0x2u8); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.cf = false; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110110dd => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.cf = true; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110110e5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110110e5); }
 let mut pc: u32 = 0x110110e5;
 loop { match pc {
 0x110110e5 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11027718u32); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x198u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  pc = 0x110110f9; continue;
 }
 0x110110f9 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.ebx.wrapping_mul(1))), 0x0u8); }
  if cpu.zf { pc = 0x1101112c; continue; }
  pc = 0x11011101; continue;
 }
 0x11011101 => {
  { cpu.sub8(cpu.r8(0x1u32.wrapping_add(cpu.edi).wrapping_add(cpu.ebx.wrapping_mul(1))), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x11011111; continue; }
  pc = 0x11011107; continue;
 }
 0x11011107 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(1))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.ecx & 0xffff == 0 { pc = 0x1101111a; continue; }
  pc = 0x1101110f; continue;
 }
 0x1101110f => {
  cpu.poll(); pc = 0x11011101; continue;
 }
 0x11011111 => {
  { let v: u32 = cpu.edi.wrapping_add(0x13u32); cpu.edi = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  cpu.poll(); pc = 0x110110f9; continue;
 }
 0x1101111a => {
  { let v: u32 = cpu.r16(0xffffffe0u32.wrapping_add(cpu.ebp)) as u32; cpu.ebx = v; }
  { let v: u8 = cpu.r8(0xbu32.wrapping_add(cpu.edi).wrapping_add(cpu.ebx.wrapping_mul(1))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edi)) as u32; cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esi, cpu.ecx); cpu.esi = v; }
  { cpu.cf = false; }
  pc = 0x11011128; continue;
 }
 0x11011128 => {
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1101112c => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.cf = true; }
  cpu.poll(); pc = 0x11011128; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11011132(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11011132); }
 let mut pc: u32 = 0x11011132;
 loop { match pc {
 0x11011132 => {
  { let v: u32 = cpu.r32(0x11027718u32); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x194u32.wrapping_add(cpu.edi)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(0x52u32); cpu.edi = v; }
  pc = 0x11011141; continue;
 }
 0x11011141 => {
  { let v: u32 = cpu.edi.wrapping_add(0x52u32); cpu.edi = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), 0x0u8); }
  if cpu.zf { pc = 0x11011171; continue; }
  pc = 0x11011149; continue;
 }
 0x11011149 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), (cpu.eax as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x11011141; continue; }
  pc = 0x1101114d; continue;
 }
 0x1101114d => {
  { let v: u16 = cpu.r8(0x1u32.wrapping_add(cpu.edi)) as u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x6u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r16(0xffffffe0u32.wrapping_add(cpu.ebp)) as u32; cpu.ecx = v; }
  if cpu.ecx == 0 { pc = 0x11011165; continue; }
  pc = 0x1101115f; continue;
 }
 0x1101115f => {
  { let v: u32 = cpu.edi.wrapping_add(0xau32); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if !cpu.zf { cpu.poll(); pc = 0x1101115f; continue; }
  pc = 0x11011165; continue;
 }
 0x11011165 => {
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x2u32.wrapping_add(cpu.ebx), v); }
  { let v: u16 = cpu.dec16(cpu.r16(0x0u32.wrapping_add(cpu.ebx))); cpu.w16(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.or8((cpu.edx as u8), 0x4u8); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.cf = false; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11011171 => {
  { cpu.cf = true; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11011173(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11011173); }
 let mut pc: u32 = 0x11011173;
 loop { match pc {
 0x11011173 => {
  { let v: u32 = cpu.r32(0x2u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) as u32; cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x11011185; continue; }
  pc = 0x1101117d; continue;
 }
 0x1101117d => {
  { let v: u32 = cpu.inc32(cpu.r32(0x2u32.wrapping_add(cpu.ebx))); cpu.w32(0x2u32.wrapping_add(cpu.ebx), v); }
  { let v: u16 = cpu.inc16(cpu.r16(0x0u32.wrapping_add(cpu.ebx))); cpu.w16(0x0u32.wrapping_add(cpu.ebx), v); }
  { cpu.cf = false; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11011185 => {
  { cpu.cf = true; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11011187(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11011187); }
 let mut pc: u32 = 0x11011187;
 loop { match pc {
 0x11011187 => {
  { let v: u32 = cpu.r32(0x2u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { cpu.sub16(cpu.r16(0x6u32.wrapping_add(cpu.ebx)), 0x0u16); }
  if cpu.zf { pc = 0x110111a3; continue; }
  pc = 0x11011191; continue;
 }
 0x11011191 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.r32(0x2u32.wrapping_add(cpu.ebx))); cpu.w32(0x2u32.wrapping_add(cpu.ebx), v); }
  { let v: u16 = cpu.dec16(cpu.r16(0x6u32.wrapping_add(cpu.ebx))); cpu.w16(0x6u32.wrapping_add(cpu.ebx), v); }
  { let v: u16 = cpu.inc16(cpu.r16(0x0u32.wrapping_add(cpu.ebx))); cpu.w16(0x0u32.wrapping_add(cpu.ebx), v); }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { cpu.poll(); pc = 0x11011187; continue; }
  pc = 0x110111a1; continue;
 }
 0x110111a1 => {
  { cpu.cf = false; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110111a3 => {
  { cpu.cf = true; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110111a8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110111a8); }
 let mut pc: u32 = 0x110111a8;
 loop { match pc {
 0x110111a8 => {
  cpu.unimplemented(0x110111a8, "Enter");
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11027718u32); cpu.ebx = v; }
  { let v: u16 = cpu.r16(0x184u32.wrapping_add(cpu.ebx)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x190u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = 0x0u16; cpu.w16(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  cpu.push(0x110111e2); f_110111e8(cpu);
  { cpu.eax = cpu.eax as u16 as i16 as i32 as u32; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110111e8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110111e8); }
 let mut pc: u32 = 0x110111e8;
 loop { match pc {
 0x110111e8 => {
  { let v: u16 = 0x0u16; cpu.w16(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = 0x0u16; cpu.w16(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = 0x0u16; cpu.w16(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = 0x0u16; cpu.w16(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x11027718u32); cpu.ebx = v; }
  { let v: u32 = cpu.r16(0xffffffe0u32.wrapping_add(cpu.ebp)) as u32; cpu.ecx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.ecx); cpu.ebx = v; }
  { let v: u8 = cpu.r8(0x186u32.wrapping_add(cpu.ebx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)).wrapping_add(0x101u32); cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x1101121d; continue;
 }
 0x1101121d => {
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.ebx = v; }
  cpu.push(0x11011225); f_1101100e(cpu);
  { let v: u8 = (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let a = ((cpu.edx >> 8) as u8); let b = (cpu.edx as u8); { let v: u8 = b; cpu.edx = (cpu.edx & 0xffff00ff) | ((v as u32) << 8); } { let v: u8 = a; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; } }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.push(0x11011234); f_1101100e(cpu);
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let a = ((cpu.edx >> 8) as u8); let b = (cpu.edx as u8); { let v: u8 = b; cpu.edx = (cpu.edx & 0xffff00ff) | ((v as u32) << 8); } { let v: u8 = a; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; } }
  { cpu.and16((cpu.edx as u16), 0x8080u16); }
  if !cpu.zf { pc = 0x1101128b; continue; }
  pc = 0x11011242; continue;
 }
 0x11011242 => {
  { cpu.and8(((cpu.ecx >> 8) as u8), 0x10u8); }
  if !cpu.zf { pc = 0x1101125f; continue; }
  pc = 0x11011247; continue;
 }
 0x11011247 => {
  { let v: u8 = cpu.sub8(((cpu.eax >> 8) as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  if cpu.zf { cpu.poll(); pc = 0x1101121d; continue; }
  pc = 0x1101124b; continue;
 }
 0x1101124b => {
  { let a = ((cpu.eax >> 8) as u8); let b = (cpu.eax as u8); { let v: u8 = b; cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); } { let v: u8 = a; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; } }
  { let v = cpu.eax as u8 as i8 as i16 as u16; cpu.set_ax(v); }
  { cpu.and8(((cpu.ecx >> 8) as u8), 0x2u8); }
  if !cpu.zf { pc = 0x11011259; continue; }
  pc = 0x11011254; continue;
 }
 0x11011254 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11011255 => {
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11011259; continue;
 }
 0x11011259 => {
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x1101121d; continue;
 }
 0x1101125f => {
  { let v = (cpu.eax as u16); cpu.esp = cpu.esp.wrapping_sub(2); cpu.w16(cpu.esp, v); }
  { let v: u16 = cpu.r16(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ebx = (cpu.ebx & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.r16(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.sub16((cpu.ebx as u16), (cpu.eax as u16)); cpu.ebx = (cpu.ebx & 0xffff0000) | v as u32; }
  if cpu.zf { pc = 0x11011279; continue; }
  pc = 0x1101126e; continue;
 }
 0x1101126e => {
  { let value = cpu.r16(cpu.esp); cpu.esp = cpu.esp.wrapping_add(2); let v: u16 = value; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.and8(((cpu.ecx >> 8) as u8), 0x2u8); }
  if !cpu.zf { cpu.poll(); pc = 0x11011255; continue; }
  pc = 0x11011275; continue;
 }
 0x11011275 => {
  { let v: u16 = (cpu.ebx as u16); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11011279 => {
  { let value = cpu.r16(cpu.esp); cpu.esp = cpu.esp.wrapping_add(2); let v: u16 = value; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u8 = ((cpu.eax >> 8) as u8).wrapping_sub((cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let a = ((cpu.eax >> 8) as u8); let b = (cpu.eax as u8); { let v: u8 = b; cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); } { let v: u8 = a; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; } }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { cpu.poll(); pc = 0x1101121d; continue; }
  pc = 0x11011283; continue;
 }
 0x11011283 => {
  { let v = cpu.eax as u8 as i8 as i16 as u16; cpu.set_ax(v); }
  { cpu.and8(((cpu.ecx >> 8) as u8), 0x2u8); }
  if !cpu.zf { cpu.poll(); pc = 0x11011255; continue; }
  pc = 0x1101128a; continue;
 }
 0x1101128a => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1101128b => {
  { cpu.and16((cpu.eax as u16), (cpu.eax as u16)); }
  if cpu.zf { pc = 0x1101129d; continue; }
  pc = 0x11011290; continue;
 }
 0x11011290 => {
  { let v: u16 = 0x7f7fu16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.and8(((cpu.edx >> 8) as u8), 0x80u8); }
  if !cpu.zf { pc = 0x1101129c; continue; }
  pc = 0x11011299; continue;
 }
 0x11011299 => {
  { let v: u16 = cpu.neg16((cpu.eax as u16)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  pc = 0x1101129c; continue;
 }
 0x1101129c => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1101129d => {
  { let v: u16 = cpu.r16(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.and16((cpu.eax as u16), (cpu.eax as u16)); }
  if cpu.zf { pc = 0x110112a7; continue; }
  pc = 0x110112a6; continue;
 }
 0x110112a6 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110112a7 => {
  { let v: u16 = cpu.r16(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.and16((cpu.eax as u16), (cpu.eax as u16)); }
  if cpu.zf { pc = 0x110112b1; continue; }
  pc = 0x110112b0; continue;
 }
 0x110112b0 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110112b1 => {
  { let v: u16 = cpu.inc16(cpu.r16(0xffffffe0u32.wrapping_add(cpu.ebp))); cpu.w16(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = cpu.r16(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16(cpu.r16(0xffffffe0u32.wrapping_add(cpu.ebp)), (cpu.ecx as u16)); }
  if (cpu.sf != cpu.of) { pc = 0x110112c3; continue; }
  pc = 0x110112bf; continue;
 }
 0x110112bf => {
  { let v: u16 = cpu.xor16((cpu.eax as u16), (cpu.eax as u16)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110112c3 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  cpu.poll(); pc = 0x110111e8; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110112d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110112d0); }
 let mut pc: u32 = 0x110112d0;
 loop { match pc {
 0x110112d0 => {
  cpu.unimplemented(0x110112d0, "Enter");
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11027718u32); cpu.ebx = v; }
  { let v: u16 = cpu.r16(0x184u32.wrapping_add(cpu.ebx)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x190u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = 0x0u16; cpu.w16(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r16(0x10u32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)), cpu.eax); cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x11011314); f_11011319(cpu);
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { cpu.esp = cpu.ebp; cpu.ebp = cpu.pop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11011319(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11011319); }
 let mut pc: u32 = 0x11011319;
 loop { match pc {
 0x11011319 => {
  { let v: u16 = 0x0u16; cpu.w16(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = 0x0u16; cpu.w16(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x11027718u32); cpu.ebx = v; }
  { let v: u32 = cpu.r16(0xffffffe0u32.wrapping_add(cpu.ebp)) as u32; cpu.ecx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.ecx); cpu.ebx = v; }
  { let v: u8 = cpu.r8(0x186u32.wrapping_add(cpu.ebx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)).wrapping_add(0x101u32); cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { cpu.and8((cpu.eax as u8), 0x10u8); }
  if cpu.zf { pc = 0x1101134a; continue; }
  pc = 0x11011346; continue;
 }
 0x11011346 => {
  { let v: u8 = 0x1u8; cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x1101134a; continue;
 }
 0x1101134a => {
  { let v: u32 = cpu.edi; cpu.w32(0xfffffff2u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1101134d; continue;
 }
 0x1101134d => {
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.ebx = v; }
  cpu.push(0x11011355); f_1101100e(cpu);
  { cpu.and8((cpu.edx as u8), 0x80u8); }
  if !cpu.zf { pc = 0x11011380; continue; }
  pc = 0x1101135a; continue;
 }
 0x1101135a => {
  { cpu.and8(((cpu.ecx >> 8) as u8), 0x10u8); }
  if !cpu.zf { pc = 0x1101136b; continue; }
  pc = 0x1101135f; continue;
 }
 0x1101135f => {
  { let v: u8 = cpu.inc8((cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)), cpu.edi); }
  if !cpu.zf { cpu.poll(); pc = 0x1101134d; continue; }
  pc = 0x11011369; continue;
 }
 0x11011369 => {
  pc = 0x110113d4; continue;
 }
 0x1101136b => {
  { let v: u16 = cpu.r16(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ebx = (cpu.ebx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.ebx as u16).wrapping_add(0x101u16); cpu.ebx = (cpu.ebx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)), cpu.edi); }
  if !cpu.zf { cpu.poll(); pc = 0x1101135f; continue; }
  pc = 0x1101137e; continue;
 }
 0x1101137e => {
  pc = 0x110113d4; continue;
 }
 0x11011380 => {
  { cpu.and8(((cpu.ecx >> 8) as u8), 0x10u8); }
  if cpu.zf { pc = 0x11011392; continue; }
  pc = 0x11011385; continue;
 }
 0x11011385 => {
  { let v: u32 = cpu.r32(0xfffffff2u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.edi, cpu.ebx); }
  if !cpu.zf { pc = 0x110113ae; continue; }
  pc = 0x1101138c; continue;
 }
 0x1101138c => {
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x110113ae; continue;
 }
 0x11011392 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.r32(0xfffffff2u32.wrapping_add(cpu.ebp))); cpu.ecx = v; }
  if cpu.ecx == 0 { pc = 0x110113ad; continue; }
  pc = 0x1101139a; continue;
 }
 0x1101139a => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp))); cpu.ebx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.inc8((cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x110113a5; continue;
 }
 0x110113a5 => {
  { cpu.sub8(cpu.r8(0xffffffffu32.wrapping_add(cpu.edi)), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x110113ad; continue; }
  pc = 0x110113aa; continue;
 }
 0x110113aa => {
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  if { cpu.ecx = cpu.ecx.wrapping_sub(1); cpu.ecx != 0 } { cpu.poll(); pc = 0x110113a5; continue; }
  pc = 0x110113ad; continue;
 }
 0x110113ad => {
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x110113ae; continue;
 }
 0x110113ae => {
  { cpu.and8(((cpu.ecx >> 8) as u8), 0x2u8); }
  if !cpu.zf { pc = 0x110113d9; continue; }
  pc = 0x110113b3; continue;
 }
 0x110113b3 => {
  { let v: u16 = cpu.inc16(cpu.r16(0xffffffe0u32.wrapping_add(cpu.ebp))); cpu.w16(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = cpu.r16(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16(cpu.r16(0xffffffe0u32.wrapping_add(cpu.ebp)), (cpu.ecx as u16)); }
  if (cpu.sf != cpu.of) { pc = 0x110113cc; continue; }
  pc = 0x110113c1; continue;
 }
 0x110113c1 => {
  { let v: u16 = 0x0u16; cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.sub32(cpu.edi, cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110113cc => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  cpu.poll(); pc = 0x11011319; continue;
 }
 0x110113d4 => {
  { let v: u32 = cpu.r16(0x10u32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110113d9 => {
  { cpu.and8(((cpu.ecx >> 8) as u8), 0x10u8); }
  if !cpu.zf { pc = 0x11011419; continue; }
  pc = 0x110113de; continue;
 }
 0x110113de => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff2u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.esi); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x3u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x110113f9; continue; }
  pc = 0x110113eb; continue;
 }
 0x110113eb => {
  if cpu.ecx == 0 { pc = 0x11011416; continue; }
  pc = 0x110113ed; continue;
 }
 0x110113ed => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = ((cpu.eax >> 8) as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edi), v); }
  pc = 0x11011416; continue;
 }
 0x110113f9 => {
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  if cpu.ecx == 0 { pc = 0x11011416; continue; }
  pc = 0x110113fe; continue;
 }
 0x110113fe => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.r16(0xfffffffeu32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffff0000) | v as u32; }
  { let a = ((cpu.eax >> 8) as u8); let b = (cpu.eax as u8); { let v: u8 = b; cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); } { let v: u8 = a; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; } }
  { let a = ((cpu.ebx >> 8) as u8); let b = (cpu.ebx as u8); { let v: u8 = b; cpu.ebx = (cpu.ebx & 0xffff00ff) | ((v as u32) << 8); } { let v: u8 = a; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; } }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xfffffffeu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  if { cpu.ecx = cpu.ecx.wrapping_sub(1); cpu.ecx != 0 } { cpu.poll(); pc = 0x110113fe; continue; }
  pc = 0x11011416; continue;
 }
 0x11011416 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.poll(); pc = 0x110113b3; continue;
 }
 0x11011419 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.r32(0xfffffff2u32.wrapping_add(cpu.ebp))); cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x2u32); }
  if cpu.cf { pc = 0x1101144a; continue; }
  pc = 0x11011427; continue;
 }
 0x11011427 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  pc = 0x11011428; continue;
 }
 0x11011428 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u16 = cpu.r16(0xfffffffdu32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffff0000) | v as u32; }
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.edi)); cpu.edx = (cpu.edx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = ((cpu.edx >> 8) as u8); cpu.w8(0x2u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xfffffffdu32.wrapping_add(cpu.edi), v); }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  if { cpu.ecx = cpu.ecx.wrapping_sub(1); cpu.ecx != 0 } { cpu.poll(); pc = 0x11011428; continue; }
  pc = 0x1101144a; continue;
 }
 0x1101144a => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  cpu.poll(); pc = 0x110113b3; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11011450(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11011450); }
 let mut pc: u32 = 0x11011450;
 loop { match pc {
 0x11011450 => {
  { let v: u32 = 0x11026d20u32; cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1101145c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1101145c); }
 let mut pc: u32 = 0x1101145c;
 loop { match pc {
 0x1101145c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x1101146b; continue; }
  pc = 0x11011467; continue;
 }
 0x11011467 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1101146b => {
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11027718u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x152u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r8(0x1u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1))) as u32; cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11011488(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11011488); }
 let mut pc: u32 = 0x11011488;
 loop { match pc {
 0x11011488 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xeu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11011496); f_1101145c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1101149c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1101149c); }
 let mut pc: u32 = 0x1101149c;
 loop { match pc {
 0x1101149c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x80u32); }
  { let v: u8 = (cpu.cf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.and32(cpu.eax, 0x1u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110114b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110114b0); }
 let mut pc: u32 = 0x110114b0;
 loop { match pc {
 0x110114b0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0xcu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110114be); f_1101145c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110114c4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110114c4); }
 let mut pc: u32 = 0x110114c4;
 loop { match pc {
 0x110114c4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0x20u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110114d2); f_1101145c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110114d8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110114d8); }
 let mut pc: u32 = 0x110114d8;
 loop { match pc {
 0x110114d8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110114e6); f_1101145c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110114ec(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110114ec); }
 let mut pc: u32 = 0x110114ec;
 loop { match pc {
 0x110114ec => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0x5eu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110114fa); f_1101145c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11011500(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11011500); }
 let mut pc: u32 = 0x11011500;
 loop { match pc {
 0x11011500 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0x8u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1101150e); f_1101145c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11011514(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11011514); }
 let mut pc: u32 = 0x11011514;
 loop { match pc {
 0x11011514 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = 0x5eu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11011523); f_1101145c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11011539; continue; }
  pc = 0x1101152a; continue;
 }
 0x1101152a => {
  { let v: u32 = cpu.ebx & 0xffu32; cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x20u32); }
  if cpu.zf { pc = 0x11011539; continue; }
  pc = 0x11011535; continue;
 }
 0x11011535 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1101153e; continue;
 }
 0x11011539 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x1101153e; continue;
 }
 0x1101153e => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11011544(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11011544); }
 let mut pc: u32 = 0x11011544;
 loop { match pc {
 0x11011544 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0x40u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11011552); f_1101145c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11011558(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11011558); }
 let mut pc: u32 = 0x11011558;
 loop { match pc {
 0x11011558 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11011566); f_1101145c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1101156c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1101156c); }
 let mut pc: u32 = 0x1101156c;
 loop { match pc {
 0x1101156c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0x4u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1101157a); f_1101145c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11011580(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11011580); }
 let mut pc: u32 = 0x11011580;
 loop { match pc {
 0x11011580 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0x10u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1101158e); f_1101145c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11011594(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11011594); }
 let mut pc: u32 = 0x11011594;
 loop { match pc {
 0x11011594 => {
  { let v: u32 = 0x11027718u32; cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x11026d20u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x218u32); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x21au32); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x224u32); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x1ccu32); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xcu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x1d1u32); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x1d6u32); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x14u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x1d8u32); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x18u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x1ddu32); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x1cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x1e2u32); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x20u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.ebx, 0x1e7u32); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x24u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x1ecu32.wrapping_add(cpu.eax)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x28u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x1edu32.wrapping_add(cpu.eax)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x29u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x1eeu32.wrapping_add(cpu.eax)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x2au32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x1efu32.wrapping_add(cpu.eax)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x2bu32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x1f0u32.wrapping_add(cpu.eax)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x2cu32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x1f1u32.wrapping_add(cpu.eax)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x2du32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x1f2u32.wrapping_add(cpu.eax)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x2eu32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x1f3u32.wrapping_add(cpu.eax)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x2fu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1101165c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1101165c); }
 let mut pc: u32 = 0x1101165c;
 loop { match pc {
 0x1101165c => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x11027718u32; cpu.ebx = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub16(cpu.r16(0x24u32.wrapping_add(cpu.eax)), 0x1u16); }
  if !cpu.zf { pc = 0x11011671; continue; }
  pc = 0x1101166c; continue;
 }
 0x1101166c => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11011671 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x99bu32; cpu.push(v); }
  cpu.push(0x1101167d); f_11017a80(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x11011694; continue; }
  pc = 0x11011688; continue;
 }
 0x11011688 => {
  { let v: u32 = 0x11026d5cu32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11011694 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u16 = 0x1u16; cpu.w16(0x24u32.wrapping_add(cpu.edx), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x301u32; cpu.push(v); }
  cpu.push(0x110116a8); f_11017a80(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  { let v: u32 = cpu.esi; cpu.w32(0x152u32.wrapping_add(cpu.eax), v); }
  if !cpu.zf { pc = 0x110116c4; continue; }
  pc = 0x110116b9; continue;
 }
 0x110116b9 => {
  cpu.push(0x110116be); f_110116f4(cpu);
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110116c4 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x152u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x101u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x156u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx.wrapping_add(0x100u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x15au32.wrapping_add(cpu.eax), v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x110116eb); f_11011748(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110116f4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110116f4); }
 let mut pc: u32 = 0x110116f4;
 loop { match pc {
 0x110116f4 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x11027718u32; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub16(cpu.r16(0x24u32.wrapping_add(cpu.eax)), 0x0u16); }
  if !cpu.zf { pc = 0x1101170a; continue; }
  pc = 0x11011703; continue;
 }
 0x11011703 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1101170a => {
  { let v: u32 = cpu.r32(0x190u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x1101171b; continue; }
  pc = 0x11011714; continue;
 }
 0x11011714 => {
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1101171a); f_110180b4(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1101171b; continue;
 }
 0x1101171b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x152u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1101172e; continue; }
  pc = 0x11011727; continue;
 }
 0x11011727 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1101172d); f_110180b4(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1101172e; continue;
 }
 0x1101172e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1101173b; continue; }
  pc = 0x11011734; continue;
 }
 0x11011734 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1101173a); f_110180b4(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1101173b; continue;
 }
 0x1101173b => {
  { let v: u32 = 0x11026d5cu32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11011748(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11011748); }
 let mut pc: u32 = 0x11011748;
 loop { match pc {
 0x11011748 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1u32; cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = 0x11027718u32; cpu.ebx = v; }
  if !cpu.zf { pc = 0x1101190b; continue; }
  pc = 0x1101176b; continue;
 }
 0x1101176b => {
  { let v: u32 = 0x6u32; cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1101190b; continue;
 }
 0x11011778 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.eax, 0x7u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11011909; continue; }
  pc = 0x11011787; continue;
 }
 0x11011787 => {
  cpu.poll(); pc = cpu.r32(0x1101178eu32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x110117ae => {
  { let v = 0x32u32; cpu.push(v); }
  { let v = 0x11026ebau32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x15eu32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110117c3); f_11002b2c(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = 0x11002ee4u32; cpu.w32(0x1a0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x1101389cu32; cpu.w32(0x1a4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esi.wrapping_add(0x160u32); cpu.esi = v; }
  pc = 0x1101190b; continue;
 }
 0x110117e9 => {
  { let v = 0x24u32; cpu.push(v); }
  { let v = 0x11026e8au32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x12eu32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110117fd); f_11002b2c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x101u32; cpu.push(v); }
  { let v = 0x11027974u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x152u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11011818); f_11002b2c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x100u32; cpu.push(v); }
  { let v = 0x11027874u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x156u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11011833); f_11002b2c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v = 0x100u32; cpu.push(v); }
  { let v = 0x11027a78u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x15au32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1101184e); f_11002b2c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x130u32); cpu.esi = v; }
  pc = 0x1101190b; continue;
 }
 0x1101185e => {
  { let v = 0x4cu32; cpu.push(v); }
  { let v = 0x11026f04u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x1a8u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11011872); f_11002b2c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x1aau32); cpu.esi = v; }
  pc = 0x1101190b; continue;
 }
 0x11011882 => {
  { let v = 0x44u32; cpu.push(v); }
  { let v = 0x11026f50u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x1f4u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11011896); f_11002b2c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x1f6u32); cpu.esi = v; }
  pc = 0x1101190b; continue;
 }
 0x110118a3 => {
  { let v = 0x709u32; cpu.push(v); }
  { let v = 0x11026f94u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x238u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110118ba); f_11002b2c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x23au32); cpu.esi = v; }
  pc = 0x1101190b; continue;
 }
 0x110118c7 => {
  { let v = 0x2eu32; cpu.push(v); }
  { let v = 0x1102769du32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x941u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110118db); f_11002b2c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x943u32); cpu.esi = v; }
  pc = 0x1101190b; continue;
 }
 0x110118e8 => {
  { let v = 0x28u32; cpu.push(v); }
  { let v = 0x110276cbu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x96fu32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110118fc); f_11002b2c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0x971u32); cpu.esi = v; }
  pc = 0x1101190b; continue;
 }
 0x11011909 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x1101190b; continue;
 }
 0x1101190b => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.edi.wrapping_add(0xffffffffu32); cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x11011778; continue; }
  pc = 0x11011918; continue;
 }
 0x11011918 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x971u32); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x943u32); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x23au32); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x1f6u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edx.wrapping_add(0x1aau32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x130u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x160u32); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(0x4eu32); cpu.eax = v; }
  { let v = 0x11027b78u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11011967); f_11007a94(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x24u32); cpu.esp = v; }
  cpu.push(0x1101196f); f_11011450(cpu);
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x1101197c; continue; }
  pc = 0x11011975; continue;
 }
 0x11011975 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x4eu32); cpu.eax = v; }
  pc = 0x1101197e; continue;
 }
 0x1101197c => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x1101197e; continue;
 }
 0x1101197e => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1101178e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1101178e); }
 let mut pc: u32 = 0x1101178e;
 loop { match pc {
 0x1101178e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)) | cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.scas(1, 0); }
  { cpu.pop(); }
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  cpu.call(0x6f1218b2); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11011984(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11011984); }
 let mut pc: u32 = 0x11011984;
 loop { match pc {
 0x11011984 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11011994); f_1101199c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1101199c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1101199c); }
 let mut pc: u32 = 0x1101199c;
 loop { match pc {
 0x1101199c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffff5cu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = 0x11027718u32; cpu.esi = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v = 0x81u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0xffffff5cu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110119c5); f_11002b9c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { cpu.sub16(cpu.r16(0x24u32.wrapping_add(cpu.edx)), 0x0u16); }
  if !cpu.zf { pc = 0x11011a44; continue; }
  pc = 0x110119d1; continue;
 }
 0x110119d1 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x11011a35; continue; }
  pc = 0x110119d5; continue;
 }
 0x110119d5 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x11027b90u32; cpu.edx = v; }
  pc = 0x110119dc; continue;
 }
 0x110119dc => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), cpu.r8(0x0u32.wrapping_add(cpu.edx))); }
  if !cpu.zf { pc = 0x11011a00; continue; }
  pc = 0x110119e2; continue;
 }
 0x110119e2 => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110119f8; continue; }
  pc = 0x110119e6; continue;
 }
 0x110119e6 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), cpu.r8(0x1u32.wrapping_add(cpu.edx))); }
  if !cpu.zf { pc = 0x11011a00; continue; }
  pc = 0x110119ee; continue;
 }
 0x110119ee => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x2u32); cpu.edx = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x110119dc; continue; }
  pc = 0x110119f8; continue;
 }
 0x110119f8 => {
  if !cpu.zf { pc = 0x11011a00; continue; }
  pc = 0x110119fa; continue;
 }
 0x110119fa => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11011a2b; continue; }
  pc = 0x11011a00; continue;
 }
 0x11011a00 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x11027b9eu32; cpu.edx = v; }
  pc = 0x11011a07; continue;
 }
 0x11011a07 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), cpu.r8(0x0u32.wrapping_add(cpu.edx))); }
  if !cpu.zf { pc = 0x11011a35; continue; }
  pc = 0x11011a0d; continue;
 }
 0x11011a0d => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x11011a23; continue; }
  pc = 0x11011a11; continue;
 }
 0x11011a11 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), cpu.r8(0x1u32.wrapping_add(cpu.edx))); }
  if !cpu.zf { pc = 0x11011a35; continue; }
  pc = 0x11011a19; continue;
 }
 0x11011a19 => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x2u32); cpu.edx = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x11011a07; continue; }
  pc = 0x11011a23; continue;
 }
 0x11011a23 => {
  if !cpu.zf { pc = 0x11011a35; continue; }
  pc = 0x11011a25; continue;
 }
 0x11011a25 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x11011a35; continue; }
  pc = 0x11011a2b; continue;
 }
 0x11011a2b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x4eu32); cpu.eax = v; }
  pc = 0x1101201d; continue;
 }
 0x11011a35 => {
  cpu.push(0x11011a3a); f_1101165c(cpu);
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x11011a44; continue; }
  pc = 0x11011a3d; continue;
 }
 0x11011a3d => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1101201d; continue;
 }
 0x11011a44 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x11011aa1; continue; }
  pc = 0x11011a48; continue;
 }
 0x11011a48 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x11027ba0u32; cpu.edx = v; }
  pc = 0x11011a4f; continue;
 }
 0x11011a4f => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), cpu.r8(0x0u32.wrapping_add(cpu.edx))); }
  if !cpu.zf { pc = 0x11011a6b; continue; }
  pc = 0x11011a55; continue;
 }
 0x11011a55 => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x11011a92; continue; }
  pc = 0x11011a59; continue;
 }
 0x11011a59 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), cpu.r8(0x1u32.wrapping_add(cpu.edx))); }
  if !cpu.zf { pc = 0x11011a6b; continue; }
  pc = 0x11011a61; continue;
 }
 0x11011a61 => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x2u32); cpu.edx = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x11011a4f; continue; }
  pc = 0x11011a6b; continue;
 }
 0x11011a6b => {
  if cpu.zf { pc = 0x11011a92; continue; }
  pc = 0x11011a6d; continue;
 }
 0x11011a6d => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x11027baeu32; cpu.edx = v; }
  pc = 0x11011a74; continue;
 }
 0x11011a74 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), cpu.r8(0x0u32.wrapping_add(cpu.edx))); }
  if !cpu.zf { pc = 0x11011aa1; continue; }
  pc = 0x11011a7a; continue;
 }
 0x11011a7a => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x11011a90; continue; }
  pc = 0x11011a7e; continue;
 }
 0x11011a7e => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), cpu.r8(0x1u32.wrapping_add(cpu.edx))); }
  if !cpu.zf { pc = 0x11011aa1; continue; }
  pc = 0x11011a86; continue;
 }
 0x11011a86 => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x2u32); cpu.edx = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x11011a74; continue; }
  pc = 0x11011a90; continue;
 }
 0x11011a90 => {
  if !cpu.zf { pc = 0x11011aa1; continue; }
  pc = 0x11011a92; continue;
 }
 0x11011a92 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11011a9b); f_11011748(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1101201d; continue;
 }
 0x11011aa1 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x11011b2e; continue; }
  pc = 0x11011aa9; continue;
 }
 0x11011aa9 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x7u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11011b25; continue; }
  pc = 0x11011ab1; continue;
 }
 0x11011ab1 => {
  cpu.poll(); pc = cpu.r32(0x11011ab8u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x11011ad8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.add32(cpu.edi, 0x4eu32); cpu.edi = v; }
  pc = 0x11011b27; continue;
 }
 0x11011adf => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.add32(cpu.edi, 0x160u32); cpu.edi = v; }
  pc = 0x11011b27; continue;
 }
 0x11011ae9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.add32(cpu.edi, 0x130u32); cpu.edi = v; }
  pc = 0x11011b27; continue;
 }
 0x11011af3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.add32(cpu.edi, 0x1aau32); cpu.edi = v; }
  pc = 0x11011b27; continue;
 }
 0x11011afd => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.add32(cpu.edi, 0x1f6u32); cpu.edi = v; }
  pc = 0x11011b27; continue;
 }
 0x11011b07 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.add32(cpu.edi, 0x23au32); cpu.edi = v; }
  pc = 0x11011b27; continue;
 }
 0x11011b11 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.add32(cpu.edi, 0x943u32); cpu.edi = v; }
  pc = 0x11011b27; continue;
 }
 0x11011b1b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.add32(cpu.edi, 0x971u32); cpu.edi = v; }
  pc = 0x11011b27; continue;
 }
 0x11011b25 => {
  { let v: u32 = cpu.xor32(cpu.edi, cpu.edi); cpu.edi = v; }
  pc = 0x11011b27; continue;
 }
 0x11011b27 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x1101201d; continue;
 }
 0x11011b2e => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ebx)), 0x0u8); }
  if !cpu.zf { pc = 0x11011b42; continue; }
  pc = 0x11011b33; continue;
 }
 0x11011b33 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11011b3c); f_110125e0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1101201d; continue;
 }
 0x11011b42 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x11011b59; continue; }
  pc = 0x11011b46; continue;
 }
 0x11011b46 => {
  { let v = 0x3bu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11011b4e); f_11002ebc(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11011b59; continue; }
  pc = 0x11011b55; continue;
 }
 0x11011b55 => {
  { let v: u8 = 0x1u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = 0x11011b5b; continue;
 }
 0x11011b59 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x11011b5b; continue;
 }
 0x11011b5b => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x11011b89; continue; }
  pc = 0x11011b5f; continue;
 }
 0x11011b5f => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11011b69); f_11012298(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x11011b82; continue; }
  pc = 0x11011b6f; continue;
 }
 0x11011b6f => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11011b7a); f_11011984(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x1101201d; continue;
 }
 0x11011b82 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1101201d; continue;
 }
 0x11011b89 => {
  { let v = 0x40u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11011b91); f_11002ebc(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11011bab; continue; }
  pc = 0x11011b9b; continue;
 }
 0x11011b9b => {
  { let v: u8 = 0x1u8; cpu.w8(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11011ba5); f_11002f40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11011bb7; continue;
 }
 0x11011bab => {
  { let v: u8 = 0x0u8; cpu.w8(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ebx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11011bb7; continue;
 }
 0x11011bb7 => {
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffff5cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11011bc6); f_11012024(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11011bd2; continue; }
  pc = 0x11011bcb; continue;
 }
 0x11011bcb => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1101201d; continue;
 }
 0x11011bd2 => {
  { let v: u32 = 0xffffff5cu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11011bde); f_110120d0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11011bea; continue; }
  pc = 0x11011be3; continue;
 }
 0x11011be3 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1101201d; continue;
 }
 0x11011bea => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0xffffffd9u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11011bf4); f_11012804(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x11011c01; continue; }
  pc = 0x11011bfa; continue;
 }
 0x11011bfa => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1101201d; continue;
 }
 0x11011c01 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x2au32.wrapping_add(cpu.eax)), 0x1u8); }
  if !cpu.zf { pc = 0x11011c0f; continue; }
  pc = 0x11011c09; continue;
 }
 0x11011c09 => {
  { cpu.sub8(cpu.r8(0x2bu32.wrapping_add(cpu.eax)), 0x1u8); }
  if cpu.zf { pc = 0x11011c27; continue; }
  pc = 0x11011c0f; continue;
 }
 0x11011c0f => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0xffffff5cu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11011c1d); f_11012338(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1101201d; continue;
 }
 0x11011c27 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x11011f90; continue; }
  pc = 0x11011c3b; continue;
 }
 0x11011c3b => {
  { let v: u32 = 0x6u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x11011f90; continue;
 }
 0x11011c48 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0xffffff5cu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11011c55); f_11012388(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11011c74; continue; }
  pc = 0x11011c5c; continue;
 }
 0x11011c5c => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0xffffff5cu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11011c6a); f_11012338(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1101201d; continue;
 }
 0x11011c74 => {
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.edx, 0x7u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11011f8e; continue; }
  pc = 0x11011c80; continue;
 }
 0x11011c80 => {
  cpu.poll(); pc = cpu.r32(0x11011c87u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x11011ca7 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r16(0x18eu32.wrapping_add(cpu.ecx)) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11011cb8); f_11017a80(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x11011cdc; continue; }
  pc = 0x11011cc4; continue;
 }
 0x11011cc4 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0xffffff5cu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11011cd2); f_11012338(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1101201d; continue;
 }
 0x11011cdc => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r16(0x184u32.wrapping_add(cpu.edx)) as u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x101u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11011cff); f_11005c64(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11011d22; continue; }
  pc = 0x11011d08; continue;
 }
 0x11011d08 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0xffffff5cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11011d18); f_11012338(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1101201d; continue;
 }
 0x11011d22 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r16(0x184u32.wrapping_add(cpu.edx)) as u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = 0xfffffff6u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x101u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11011d4c); f_11005c64(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11011d6f; continue; }
  pc = 0x11011d55; continue;
 }
 0x11011d55 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0xffffff5cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11011d65); f_11012338(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1101201d; continue;
 }
 0x11011d6f => {
  { cpu.sub16(cpu.r16(0xfffffff6u32.wrapping_add(cpu.ebp)), 0x0u16); }
  if cpu.zf { pc = 0x11011dbe; continue; }
  pc = 0x11011d76; continue;
 }
 0x11011d76 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r16(0xfffffff6u32.wrapping_add(cpu.ebp)) as i16 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11011d96); f_11005c64(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11011db9; continue; }
  pc = 0x11011d9f; continue;
 }
 0x11011d9f => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0xffffff5cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11011daf); f_11012338(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1101201d; continue;
 }
 0x11011db9 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)).wrapping_add(cpu.edi); cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11011dc3; continue;
 }
 0x11011dbe => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11011dc3; continue;
 }
 0x11011dc3 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = 0xfffffff6u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11011dd2); f_11005c64(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11011df5; continue; }
  pc = 0x11011ddb; continue;
 }
 0x11011ddb => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0xffffff5cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11011deb); f_11012338(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1101201d; continue;
 }
 0x11011df5 => {
  { cpu.sub16(cpu.r16(0xfffffff6u32.wrapping_add(cpu.ebp)), 0x0u16); }
  if cpu.zf { pc = 0x11011e42; continue; }
  pc = 0x11011dfc; continue;
 }
 0x11011dfc => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r16(0xfffffff6u32.wrapping_add(cpu.ebp)) as i16 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11011e1a); f_11005c64(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11011e3d; continue; }
  pc = 0x11011e23; continue;
 }
 0x11011e23 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0xffffff5cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11011e33); f_11012338(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1101201d; continue;
 }
 0x11011e3d => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)).wrapping_add(cpu.edi); cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11011e47; continue;
 }
 0x11011e42 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11011e47; continue;
 }
 0x11011e47 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = 0xfffffff6u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11011e56); f_11005c64(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11011e79; continue; }
  pc = 0x11011e5f; continue;
 }
 0x11011e5f => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0xffffff5cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11011e6f); f_11012338(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1101201d; continue;
 }
 0x11011e79 => {
  { cpu.sub16(cpu.r16(0xfffffff6u32.wrapping_add(cpu.ebp)), 0x0u16); }
  if cpu.zf { pc = 0x11011ec3; continue; }
  pc = 0x11011e80; continue;
 }
 0x11011e80 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r16(0xfffffff6u32.wrapping_add(cpu.ebp)) as i16 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11011ea0); f_11005c64(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11011ec8; continue; }
  pc = 0x11011ea9; continue;
 }
 0x11011ea9 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0xffffff5cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11011eb9); f_11012338(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1101201d; continue;
 }
 0x11011ec3 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11011ec8; continue;
 }
 0x11011ec8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x110111a8u32; cpu.w32(0x1a0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x110112d0u32; cpu.w32(0x1a4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x190u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x11011eef; continue; }
  pc = 0x11011ee8; continue;
 }
 0x11011ee8 => {
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11011eee); f_110180b4(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11011eef; continue;
 }
 0x11011eef => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x160u32); cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x190u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x194u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x198u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x19cu32.wrapping_add(cpu.eax), v); }
  pc = 0x11011f90; continue;
 }
 0x11011f1f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x152u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x101u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x156u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x156u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x100u32); cpu.edx = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x130u32); cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x15au32.wrapping_add(cpu.eax), v); }
  pc = 0x11011f90; continue;
 }
 0x11011f51 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x1aau32); cpu.edi = v; }
  pc = 0x11011f90; continue;
 }
 0x11011f5b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x1f6u32); cpu.edi = v; }
  pc = 0x11011f90; continue;
 }
 0x11011f65 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x23au32); cpu.edi = v; }
  pc = 0x11011f90; continue;
 }
 0x11011f6f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x943u32); cpu.edi = v; }
  pc = 0x11011f90; continue;
 }
 0x11011f79 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x993u32.wrapping_add(cpu.eax)), 0x0u32); }
  if cpu.zf { pc = 0x11011f90; continue; }
  pc = 0x11011f84; continue;
 }
 0x11011f84 => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x971u32); cpu.edi = v; }
  pc = 0x11011f90; continue;
 }
 0x11011f8e => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x11011f90; continue;
 }
 0x11011f90 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)).wrapping_add(0xffffffffu32); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x11011c48; continue; }
  pc = 0x11011f9f; continue;
 }
 0x11011f9f => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11011fa8); f_11005c0c(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x971u32); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x943u32); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x23au32); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x1f6u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edx.wrapping_add(0x1aau32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x130u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x160u32); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(0x4eu32); cpu.eax = v; }
  { let v = 0x11027bb0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11011ff8); f_11007a94(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x24u32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x11012006; continue; }
  pc = 0x11012001; continue;
 }
 0x11012001 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x4eu32); cpu.edi = v; }
  pc = 0x11012006; continue;
 }
 0x11012006 => {
  { cpu.sub32(cpu.r32(0xffffffd9u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11012016; continue; }
  pc = 0x1101200c; continue;
 }
 0x1101200c => {
  { let v: u32 = 0xffffffd9u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11012015); f_110127ac(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11012016; continue;
 }
 0x11012016 => {
  cpu.push(0x1101201b); f_11011594(cpu);
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x1101201d; continue;
 }
 0x1101201d => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11011ab8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11011ab8); }
 let mut pc: u32 = 0x11011ab8;
 loop { match pc {
 0x11011ab8 => {
  { let a = cpu.st(0); let b = cpu.rf32(0x0u32.wrapping_add(cpu.edx)); cpu.fcom(a, b); cpu.fpop();  }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v = cpu.fi16(cpu.st(0)); cpu.w16(0x0u32.wrapping_add(cpu.edx), v); cpu.fpop(); }
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  cpu.call(0x4121bdf); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11011c87(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11011c87); }
 let mut pc: u32 = 0x11011c87;
 loop { match pc {
 0x11011c48 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0xffffff5cu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11011c55); f_11012388(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11011c74; continue; }
  pc = 0x11011c5c; continue;
 }
 0x11011c5c => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0xffffff5cu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11011c6a); f_11012338(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1101201d; continue;
 }
 0x11011c74 => {
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.edx, 0x7u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11011f8e; continue; }
  pc = 0x11011c80; continue;
 }
 0x11011c80 => {
  cpu.poll(); pc = cpu.r32(0x11011c87u32.wrapping_add(cpu.edx.wrapping_mul(4))); continue;
 }
 0x11011c87 => {
  { let _ = cpu.r16(0x0u32.wrapping_add(cpu.edi)); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.cmps(4, 0); }
  { let v: u8 = cpu.sbb8((cpu.eax as u8), 0x1u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.adc32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), cpu.ebx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { cpu.pop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { cpu.pop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { cpu.pop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.pop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  cpu.unimplemented(0x11011c9f, "Outsd");
  { cpu.pop(); }
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.sf { pc = 0x11011cc4; continue; }
  pc = 0x11011ca5; continue;
 }
 0x11011ca5 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x11011ca7; continue;
 }
 0x11011ca7 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r16(0x18eu32.wrapping_add(cpu.ecx)) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11011cb8); f_11017a80(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x11011cdc; continue; }
  pc = 0x11011cc4; continue;
 }
 0x11011cc4 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0xffffff5cu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11011cd2); f_11012338(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1101201d; continue;
 }
 0x11011cdc => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r16(0x184u32.wrapping_add(cpu.edx)) as u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x101u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11011cff); f_11005c64(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11011d22; continue; }
  pc = 0x11011d08; continue;
 }
 0x11011d08 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0xffffff5cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11011d18); f_11012338(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1101201d; continue;
 }
 0x11011d22 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r16(0x184u32.wrapping_add(cpu.edx)) as u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = 0xfffffff6u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x101u32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11011d4c); f_11005c64(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11011d6f; continue; }
  pc = 0x11011d55; continue;
 }
 0x11011d55 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0xffffff5cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11011d65); f_11012338(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1101201d; continue;
 }
 0x11011d6f => {
  { cpu.sub16(cpu.r16(0xfffffff6u32.wrapping_add(cpu.ebp)), 0x0u16); }
  if cpu.zf { pc = 0x11011dbe; continue; }
  pc = 0x11011d76; continue;
 }
 0x11011d76 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r16(0xfffffff6u32.wrapping_add(cpu.ebp)) as i16 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11011d96); f_11005c64(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11011db9; continue; }
  pc = 0x11011d9f; continue;
 }
 0x11011d9f => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0xffffff5cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11011daf); f_11012338(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1101201d; continue;
 }
 0x11011db9 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)).wrapping_add(cpu.edi); cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11011dc3; continue;
 }
 0x11011dbe => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11011dc3; continue;
 }
 0x11011dc3 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = 0xfffffff6u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11011dd2); f_11005c64(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11011df5; continue; }
  pc = 0x11011ddb; continue;
 }
 0x11011ddb => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0xffffff5cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11011deb); f_11012338(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1101201d; continue;
 }
 0x11011df5 => {
  { cpu.sub16(cpu.r16(0xfffffff6u32.wrapping_add(cpu.ebp)), 0x0u16); }
  if cpu.zf { pc = 0x11011e42; continue; }
  pc = 0x11011dfc; continue;
 }
 0x11011dfc => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r16(0xfffffff6u32.wrapping_add(cpu.ebp)) as i16 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11011e1a); f_11005c64(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11011e3d; continue; }
  pc = 0x11011e23; continue;
 }
 0x11011e23 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0xffffff5cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11011e33); f_11012338(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1101201d; continue;
 }
 0x11011e3d => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)).wrapping_add(cpu.edi); cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11011e47; continue;
 }
 0x11011e42 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11011e47; continue;
 }
 0x11011e47 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = 0xfffffff6u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11011e56); f_11005c64(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11011e79; continue; }
  pc = 0x11011e5f; continue;
 }
 0x11011e5f => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0xffffff5cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11011e6f); f_11012338(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1101201d; continue;
 }
 0x11011e79 => {
  { cpu.sub16(cpu.r16(0xfffffff6u32.wrapping_add(cpu.ebp)), 0x0u16); }
  if cpu.zf { pc = 0x11011ec3; continue; }
  pc = 0x11011e80; continue;
 }
 0x11011e80 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r16(0xfffffff6u32.wrapping_add(cpu.ebp)) as i16 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11011ea0); f_11005c64(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11011ec8; continue; }
  pc = 0x11011ea9; continue;
 }
 0x11011ea9 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0xffffff5cu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11011eb9); f_11012338(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1101201d; continue;
 }
 0x11011ec3 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11011ec8; continue;
 }
 0x11011ec8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = 0x110111a8u32; cpu.w32(0x1a0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x110112d0u32; cpu.w32(0x1a4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x190u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x11011eef; continue; }
  pc = 0x11011ee8; continue;
 }
 0x11011ee8 => {
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11011eee); f_110180b4(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11011eef; continue;
 }
 0x11011eef => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x160u32); cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x190u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x194u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x198u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x19cu32.wrapping_add(cpu.eax), v); }
  pc = 0x11011f90; continue;
 }
 0x11011f1f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x152u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x101u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x156u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x156u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x100u32); cpu.edx = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x130u32); cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x15au32.wrapping_add(cpu.eax), v); }
  pc = 0x11011f90; continue;
 }
 0x11011f51 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x1aau32); cpu.edi = v; }
  pc = 0x11011f90; continue;
 }
 0x11011f5b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x1f6u32); cpu.edi = v; }
  pc = 0x11011f90; continue;
 }
 0x11011f65 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x23au32); cpu.edi = v; }
  pc = 0x11011f90; continue;
 }
 0x11011f6f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x943u32); cpu.edi = v; }
  pc = 0x11011f90; continue;
 }
 0x11011f79 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x993u32.wrapping_add(cpu.eax)), 0x0u32); }
  if cpu.zf { pc = 0x11011f90; continue; }
  pc = 0x11011f84; continue;
 }
 0x11011f84 => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x971u32); cpu.edi = v; }
  pc = 0x11011f90; continue;
 }
 0x11011f8e => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x11011f90; continue;
 }
 0x11011f90 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)).wrapping_add(0xffffffffu32); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x11011c48; continue; }
  pc = 0x11011f9f; continue;
 }
 0x11011f9f => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11011fa8); f_11005c0c(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x971u32); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x943u32); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x23au32); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x1f6u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edx.wrapping_add(0x1aau32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x130u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x160u32); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_add(0x4eu32); cpu.eax = v; }
  { let v = 0x11027bb0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11011ff8); f_11007a94(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x24u32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x11012006; continue; }
  pc = 0x11012001; continue;
 }
 0x11012001 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x4eu32); cpu.edi = v; }
  pc = 0x11012006; continue;
 }
 0x11012006 => {
  { cpu.sub32(cpu.r32(0xffffffd9u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11012016; continue; }
  pc = 0x1101200c; continue;
 }
 0x1101200c => {
  { let v: u32 = 0xffffffd9u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11012015); f_110127ac(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11012016; continue;
 }
 0x11012016 => {
  cpu.push(0x1101201b); f_11011594(cpu);
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x1101201d; continue;
 }
 0x1101201d => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11012024(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11012024); }
 let mut pc: u32 = 0x11012024;
 loop { match pc {
 0x11012024 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = 0x1102771cu32; cpu.push(v); }
  cpu.push(0x11012036); f_11012658(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x11012042; continue; }
  pc = 0x1101203a; continue;
 }
 0x1101203a => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x110120ca; continue;
 }
 0x11012042 => {
  { let v = 0x8000u32; cpu.push(v); }
  { let v = 0x1102771cu32; cpu.push(v); }
  cpu.push(0x11012051); f_11005c5c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x70u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x1101206a; continue; }
  pc = 0x1101205a; continue;
 }
 0x1101205a => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012062); f_11012338(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x110120ca; continue;
 }
 0x1101206a => {
  { let v = 0x26u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11012076); f_11005c64(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1101208f; continue; }
  pc = 0x1101207f; continue;
 }
 0x1101207f => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012087); f_11012338(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x110120ca; continue;
 }
 0x1101208f => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { cpu.sub8(cpu.r8(0x20u32.wrapping_add(cpu.ebx)), 0x1u8); }
  if !cpu.zf { pc = 0x1101209d; continue; }
  pc = 0x11012097; continue;
 }
 0x11012097 => {
  { cpu.sub8(cpu.r8(0x21u32.wrapping_add(cpu.ebx)), 0x0u8); }
  if cpu.zf { pc = 0x1101209e; continue; }
  pc = 0x1101209d; continue;
 }
 0x1101209d => {
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  pc = 0x1101209e; continue;
 }
 0x1101209e => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  if !cpu.zf { pc = 0x110120b1; continue; }
  pc = 0x110120a1; continue;
 }
 0x110120a1 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110120a9); f_11012338(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x110120ca; continue;
 }
 0x110120b1 => {
  { cpu.sub16(cpu.r16(0x24u32.wrapping_add(cpu.ebx)), 0x0u16); }
  if !cpu.zf { pc = 0x110120c8; continue; }
  pc = 0x110120b8; continue;
 }
 0x110120b8 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110120c0); f_11012338(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x110120ca; continue;
 }
 0x110120c8 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x110120ca; continue;
 }
 0x110120ca => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110120d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110120d0); }
 let mut pc: u32 = 0x110120d0;
 loop { match pc {
 0x110120d0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  pc = 0x11012125; continue;
 }
 0x110120e0 => {
  { let v = 0x26u32; cpu.push(v); }
  { let v: u32 = 0x26u32.wrapping_add(cpu.ebx); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110120ef); f_11005c64(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1101210c; continue; }
  pc = 0x110120f9; continue;
 }
 0x110120f9 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012101); f_11012338(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x11012196; continue;
 }
 0x1101210c => {
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1101211a); f_11002fa8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1101212d; continue; }
  pc = 0x11012124; continue;
 }
 0x11012124 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x11012125; continue;
 }
 0x11012125 => {
  { let v: u32 = cpu.r16(0x24u32.wrapping_add(cpu.ebx)) as u32; cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x110120e0; continue; }
  pc = 0x1101212d; continue;
 }
 0x1101212d => {
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11012143; continue; }
  pc = 0x11012133; continue;
 }
 0x11012133 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1101213b); f_11012338(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x11012196; continue;
 }
 0x11012143 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11012152); f_11005c54(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x11012168; continue; }
  pc = 0x11012158; continue;
 }
 0x11012158 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012160); f_11012338(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x11012196; continue;
 }
 0x11012168 => {
  { let v = 0x4eu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11027718u32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1101217a); f_11005c64(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11012194; continue; }
  pc = 0x11012184; continue;
 }
 0x11012184 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1101218c); f_11012338(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x11012196; continue;
 }
 0x11012194 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11012196; continue;
 }
 0x11012196 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110121a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110121a0); }
 let mut pc: u32 = 0x110121a0;
 loop { match pc {
 0x110121a0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = 0xfffffffeu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110121b9); f_11005c64(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110121d5; continue; }
  pc = 0x110121c2; continue;
 }
 0x110121c2 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110121ca); f_11012338(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x11012291; continue;
 }
 0x110121d5 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x11012282; continue;
 }
 0x110121dc => {
  { let v = 0x24u32; cpu.push(v); }
  { let v: u32 = 0x4cu32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110121eb); f_11005c64(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11012207; continue; }
  pc = 0x110121f4; continue;
 }
 0x110121f4 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110121fc); f_11012338(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x11012291; continue;
 }
 0x11012207 => {
  { cpu.sub8(cpu.r8(0x7cu32.wrapping_add(cpu.ebx)), 0x0u8); }
  if cpu.zf { pc = 0x11012230; continue; }
  pc = 0x1101220d; continue;
 }
 0x1101220d => {
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0x4eu32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1101221e); f_11002fa8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11012258; continue; }
  pc = 0x11012225; continue;
 }
 0x11012225 => {
  { cpu.sub16(cpu.r16(0x6eu32.wrapping_add(cpu.ebx)), 0x0u16); }
  if cpu.zf { pc = 0x11012258; continue; }
  pc = 0x1101222c; continue;
 }
 0x1101222c => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11012291; continue;
 }
 0x11012230 => {
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0x4eu32.wrapping_add(cpu.ebx); cpu.edx = v; }
  pc = 0x11012236; continue;
 }
 0x11012236 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), cpu.r8(0x0u32.wrapping_add(cpu.edx))); }
  if !cpu.zf { pc = 0x11012258; continue; }
  pc = 0x1101223c; continue;
 }
 0x1101223c => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x11012252; continue; }
  pc = 0x11012240; continue;
 }
 0x11012240 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), cpu.r8(0x1u32.wrapping_add(cpu.edx))); }
  if !cpu.zf { pc = 0x11012258; continue; }
  pc = 0x11012248; continue;
 }
 0x11012248 => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x2u32); cpu.edx = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x11012236; continue; }
  pc = 0x11012252; continue;
 }
 0x11012252 => {
  if !cpu.zf { pc = 0x11012258; continue; }
  pc = 0x11012254; continue;
 }
 0x11012254 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11012291; continue;
 }
 0x11012258 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r16(0x4cu32.wrapping_add(cpu.ebx)) as u32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(0x24u32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1101226b); f_11005c54(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x11012281; continue; }
  pc = 0x11012271; continue;
 }
 0x11012271 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012279); f_11012338(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x11012291; continue;
 }
 0x11012281 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x11012282; continue;
 }
 0x11012282 => {
  { let v: u32 = cpu.r16(0xfffffffeu32.wrapping_add(cpu.ebp)) as i16 as i32 as u32; cpu.edx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x110121dc; continue; }
  pc = 0x1101228e; continue;
 }
 0x1101228e => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x11012291; continue;
 }
 0x11012291 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11012298(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11012298); }
 let mut pc: u32 = 0x11012298;
 loop { match pc {
 0x11012298 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffff20u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = 0xffffff20u32.wrapping_add(cpu.ebp); cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.ebx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let a = cpu.edi; let b = cpu.esi; { let v: u32 = b; cpu.edi = v; } { let v: u32 = a; cpu.esi = v; } }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = 0xffffff20u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  pc = 0x110122d7; continue;
 }
 0x110122d7 => {
  { let v = 0x3bu32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110122df); f_11002ebc(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11012321; continue; }
  pc = 0x110122e8; continue;
 }
 0x110122e8 => {
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x11012304; continue; }
  pc = 0x110122f1; continue;
 }
 0x110122f1 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110122f8); f_11011984(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1101231c; continue; }
  pc = 0x110122ff; continue;
 }
 0x110122ff => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1101232e; continue;
 }
 0x11012304 => {
  { cpu.sub32(cpu.ebx, cpu.r32(0x8u32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { pc = 0x1101231c; continue; }
  pc = 0x11012309; continue;
 }
 0x11012309 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012310); f_11011984(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1101231c; continue; }
  pc = 0x11012317; continue;
 }
 0x11012317 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1101232e; continue;
 }
 0x1101231c => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  pc = 0x11012326; continue;
 }
 0x11012321 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1101232e; continue;
 }
 0x11012326 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x8u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x110122d7; continue; }
  pc = 0x1101232c; continue;
 }
 0x1101232c => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1101232e; continue;
 }
 0x1101232e => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11012338(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11012338); }
 let mut pc: u32 = 0x11012338;
 loop { match pc {
 0x11012338 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11012352; continue; }
  pc = 0x1101234b; continue;
 }
 0x1101234b => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11012351); f_11005c0c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11012352; continue;
 }
 0x11012352 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1101235d; continue; }
  pc = 0x11012356; continue;
 }
 0x11012356 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1101235c); f_110180b4(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1101235d; continue;
 }
 0x1101235d => {
  { let v: u32 = cpu.r32(0x11027718u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x7du32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11012372; continue; }
  pc = 0x1101236d; continue;
 }
 0x1101236d => {
  { let v: u32 = cpu.eax; cpu.w32(0x11027718u32, v); }
  pc = 0x11012372; continue;
 }
 0x11012372 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11012382; continue; }
  pc = 0x11012378; continue;
 }
 0x11012378 => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11012381); f_110127ac(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11012382; continue;
 }
 0x11012382 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11012388(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11012388); }
 let mut pc: u32 = 0x11012388;
 loop { match pc {
 0x11012388 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x7u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11012543; continue; }
  pc = 0x110123a2; continue;
 }
 0x110123a2 => {
  cpu.poll(); pc = cpu.r32(0x110123a9u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x110123c9 => {
  { let v: u32 = cpu.r32(0x11027718u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11027718u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x182u32); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x36u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x11027718u32); cpu.ecx = v; }
  { let v: u32 = 0xeu32; cpu.esi = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x15eu32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1101254b; continue;
 }
 0x110123ff => {
  { let v: u32 = cpu.r32(0x11027718u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11027718u32); cpu.ecx = v; }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { let v: u32 = 0x301u32; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x152u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x32u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x11027718u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x12eu32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1101254b; continue;
 }
 0x11012435 => {
  { let v: u32 = cpu.r32(0x11027718u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11027718u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x1ccu32); cpu.ecx = v; }
  { let v: u32 = 0x4u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x3eu32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x11027718u32); cpu.ecx = v; }
  { let v: u32 = 0x28u32; cpu.esi = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x1a8u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1101254b; continue;
 }
 0x1101246b => {
  { let v: u32 = cpu.r32(0x11027718u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11027718u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x218u32); cpu.ecx = v; }
  { let v: u32 = 0x8u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x42u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x11027718u32); cpu.ecx = v; }
  { let v: u32 = 0x20u32; cpu.esi = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x1f4u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1101254b; continue;
 }
 0x110124a1 => {
  { let v: u32 = cpu.r32(0x11027718u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11027718u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x25cu32); cpu.ecx = v; }
  { let v: u32 = 0x10u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x3au32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x11027718u32); cpu.ecx = v; }
  { let v: u32 = 0x6e5u32; cpu.esi = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x238u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1101254b; continue;
 }
 0x110124d4 => {
  { let v: u32 = cpu.r32(0x11027718u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11027718u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x965u32); cpu.ecx = v; }
  { let v: u32 = 0x20u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x46u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x11027718u32); cpu.ecx = v; }
  { let v: u32 = 0xau32; cpu.esi = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x941u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1101254b; continue;
 }
 0x11012507 => {
  { let v: u32 = cpu.r32(0x11027718u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11027718u32); cpu.edx = v; }
  { let v: u32 = 0x40u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x993u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.r32(0x4au32.wrapping_add(cpu.edx)); cpu.edx = v; }
  if !cpu.zf { pc = 0x1101252d; continue; }
  pc = 0x11012525; continue;
 }
 0x11012525 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x110125d9; continue;
 }
 0x1101252d => {
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x11027718u32); cpu.ecx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x96fu32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1101254b; continue;
 }
 0x11012543 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x110125d9; continue;
 }
 0x1101254b => {
  { let v: u32 = cpu.r32(0x11027718u32); cpu.ecx = v; }
  { let v: u32 = cpu.r16(0x30u32.wrapping_add(cpu.ecx)) as u32; cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x1101255e; continue; }
  pc = 0x11012559; continue;
 }
 0x11012559 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x110125d9; continue;
 }
 0x1101255e => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1101256a); f_11005c54(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x11012580; continue; }
  pc = 0x11012570; continue;
 }
 0x11012570 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012578); f_11012338(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x110125d9; continue;
 }
 0x11012580 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012586); f_110121a0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110125d2; continue; }
  pc = 0x1101258b; continue;
 }
 0x1101258b => {
  { cpu.sub32(cpu.edi, 0x7u32); }
  if !cpu.zf { pc = 0x11012597; continue; }
  pc = 0x11012590; continue;
 }
 0x11012590 => {
  { let v: u32 = cpu.r16(0x4cu32.wrapping_add(cpu.ebx)) as u32; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(0x20u32); cpu.esi = v; }
  pc = 0x11012597; continue;
 }
 0x11012597 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x70u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110125a5); f_11005c64(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110125be; continue; }
  pc = 0x110125ae; continue;
 }
 0x110125ae => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110125b6); f_11012338(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x110125d9; continue;
 }
 0x110125be => {
  { let v = 0x24u32; cpu.push(v); }
  { let v: u32 = cpu.ebx.wrapping_add(0x4cu32); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110125cd); f_11002b2c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110125d7; continue;
 }
 0x110125d2 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x110125d9; continue;
 }
 0x110125d7 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x110125d9; continue;
 }
 0x110125d9 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110123a9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110123a9); }
 let mut pc: u32 = 0x110123a9;
 loop { match pc {
 0x110123a9 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.eax & 0x23c91101u32; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  cpu.poll(); pc = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110125e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110125e0); }
 let mut pc: u32 = 0x110125e0;
 loop { match pc {
 0x110125e0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x110276f8u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110125f3); f_1101a100(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11012606; continue; }
  pc = 0x110125fa; continue;
 }
 0x110125fa => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012601); f_11011984(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x11012654; continue;
 }
 0x11012606 => {
  { cpu.sub32(cpu.ebx, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x11012630; continue; }
  pc = 0x1101260b; continue;
 }
 0x1101260b => {
  { cpu.sub32(cpu.ebx, 0x7u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11012630; continue; }
  pc = 0x11012610; continue;
 }
 0x11012610 => {
  { let v: u32 = cpu.r32(0x110276f8u32.wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1101261d); f_1101a100(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11012630; continue; }
  pc = 0x11012624; continue;
 }
 0x11012624 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1101262b); f_11011984(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x11012654; continue;
 }
 0x11012630 => {
  { let v = 0x11027bc6u32; cpu.push(v); }
  cpu.push(0x1101263a); f_1101a100(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1101264d; continue; }
  pc = 0x11012641; continue;
 }
 0x11012641 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012648); f_11011984(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x11012654; continue;
 }
 0x1101264d => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012653); f_11011748(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11012654; continue;
 }
 0x11012654 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11012658(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11012658); }
 let mut pc: u32 = 0x11012658;
 loop { match pc {
 0x11012658 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffff7e0u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0xfffff7e0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012676); f_110060d8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110126a8; continue; }
  pc = 0x1101267d; continue;
 }
 0x1101267d => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = 0x1102771cu32; cpu.esi = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let a = cpu.edi; let b = cpu.esi; { let v: u32 = b; cpu.edi = v; } { let v: u32 = a; cpu.esi = v; } }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x110127a5; continue;
 }
 0x110126a8 => {
  { let v: u32 = 0xfffffeffu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0xfffffdffu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xfffffcffu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffcfcu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11028484u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110126d0); f_11005c3c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = 0xfffffbfbu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0xfffffafbu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xfffff9fbu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xfffff9f8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110126f5); f_11005c3c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = 0xfffffbfbu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xfffffafbu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = 0xfffffcffu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffcfcu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0xfffff8f0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11012720); f_11006188(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0xfffff7e0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffff8f0u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11012738); f_110060d8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1101276b; continue; }
  pc = 0x1101273f; continue;
 }
 0x1101273f => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0xfffff8f0u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = 0x1102771cu32; cpu.esi = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let a = cpu.edi; let b = cpu.esi; { let v: u32 = b; cpu.edi = v; } { let v: u32 = a; cpu.esi = v; } }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x110127a5; continue;
 }
 0x1101276b => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012771); f_1101a60c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110127a2; continue; }
  pc = 0x11012778; continue;
 }
 0x11012778 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = 0x1102771cu32; cpu.esi = v; }
  { let a = cpu.edi; let b = cpu.esi; { let v: u32 = b; cpu.edi = v; } { let v: u32 = a; cpu.esi = v; } }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x110127a5; continue;
 }
 0x110127a2 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x110127a5; continue;
 }
 0x110127a5 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110127ac(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110127ac); }
 let mut pc: u32 = 0x110127ac;
 loop { match pc {
 0x110127ac => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.sub16(cpu.r16(0x24u32.wrapping_add(cpu.eax)), 0x0u16); }
  if !cpu.zf { pc = 0x110127c4; continue; }
  pc = 0x110127bc; continue;
 }
 0x110127bc => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110127c4 => {
  { let v: u32 = cpu.r32(0x190u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x110127d5; continue; }
  pc = 0x110127ce; continue;
 }
 0x110127ce => {
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110127d4); f_110180b4(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x110127d5; continue;
 }
 0x110127d5 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x152u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110127e8; continue; }
  pc = 0x110127e1; continue;
 }
 0x110127e1 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110127e7); f_110180b4(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x110127e8; continue;
 }
 0x110127e8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110127f5; continue; }
  pc = 0x110127ee; continue;
 }
 0x110127ee => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110127f4); f_110180b4(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x110127f5; continue;
 }
 0x110127f5 => {
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11012804(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11012804); }
 let mut pc: u32 = 0x11012804;
 loop { match pc {
 0x11012804 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x99bu32; cpu.push(v); }
  cpu.push(0x1101281c); f_11017a80(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x1101282f; continue; }
  pc = 0x11012827; continue;
 }
 0x11012827 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x110129bf; continue;
 }
 0x1101282f => {
  { let v = 0x99bu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1101283d); f_11002b2c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u16 = 0x1u16; cpu.w16(0x24u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u16 = cpu.r16(0x18eu32.wrapping_add(cpu.eax)); cpu.edi = (cpu.edi & 0xffff0000) | v as u32; }
  { cpu.and16((cpu.edi as u16), (cpu.edi as u16)); }
  if (cpu.cf || cpu.zf) { pc = 0x1101294b; continue; }
  pc = 0x1101285a; continue;
 }
 0x1101285a => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = (cpu.edi as u16) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11012865); f_11017a80(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x190u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x190u32.wrapping_add(cpu.ecx)), 0x0u32); }
  if !cpu.zf { pc = 0x1101288a; continue; }
  pc = 0x1101287b; continue;
 }
 0x1101287b => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012881); f_110127ac(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x110129bf; continue;
 }
 0x1101288a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r16(0x18eu32.wrapping_add(cpu.eax)) as u32; cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x190u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x190u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110128a9); f_11002b2c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x194u32.wrapping_add(cpu.ecx)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x110128e1; continue; }
  pc = 0x110128b8; continue;
 }
 0x110128b8 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0x190u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  { let v: u32 = 0x52u32; cpu.ecx = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x190u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x194u32.wrapping_add(cpu.ecx), v); }
  pc = 0x110128e1; continue;
 }
 0x110128e1 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x198u32.wrapping_add(cpu.ecx)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x11012914; continue; }
  pc = 0x110128ed; continue;
 }
 0x110128ed => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0x190u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  { let v: u32 = 0x13u32; cpu.ecx = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(8)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x198u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x198u32.wrapping_add(cpu.ecx), v); }
  pc = 0x11012914; continue;
 }
 0x11012914 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x19cu32.wrapping_add(cpu.ecx)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x11012955; continue; }
  pc = 0x11012920; continue;
 }
 0x11012920 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0x190u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  { let v: u32 = 0x16u32; cpu.ecx = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x19cu32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x19cu32.wrapping_add(cpu.ecx), v); }
  pc = 0x11012955; continue;
 }
 0x1101294b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x190u32.wrapping_add(cpu.eax), v); }
  pc = 0x11012955; continue;
 }
 0x11012955 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x301u32; cpu.push(v); }
  cpu.push(0x11012961); f_11017a80(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  { let v: u32 = cpu.edi; cpu.w32(0x152u32.wrapping_add(cpu.eax), v); }
  if !cpu.zf { pc = 0x1101297e; continue; }
  pc = 0x11012972; continue;
 }
 0x11012972 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012978); f_110127ac(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x110129bf; continue;
 }
 0x1101297e => {
  { let v = 0x301u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x152u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x152u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1101299a); f_11002b2c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x152u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x101u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x156u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx.wrapping_add(0x100u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x15au32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x110129bf; continue;
 }
 0x110129bf => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110129c4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110129c4); }
 let mut pc: u32 = 0x110129c4;
 loop { match pc {
 0x110129c4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x11027718u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x1a0u32.wrapping_add(cpu.ecx)); cpu.push(0x110129db); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110129e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110129e0); }
 let mut pc: u32 = 0x110129e0;
 loop { match pc {
 0x110129e0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffe0u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1u32; cpu.esi = v; }
  pc = 0x110130f0; continue;
 }
 0x110129fb => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x25u8); }
  if cpu.zf { pc = 0x11012a12; continue; }
  pc = 0x11012a04; continue;
 }
 0x11012a04 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110130ea; continue;
 }
 0x11012a12 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x11027bccu32; cpu.esi = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { cpu.movs(2, false); }
  { cpu.movs(1, false); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x11012a23; continue;
 }
 0x11012a23 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edx)) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xffffffdbu32); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x54u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110130b2; continue; }
  pc = 0x11012a38; continue;
 }
 0x11012a38 => {
  { let v: u8 = cpu.r8(0x11012a45u32.wrapping_add(cpu.ecx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  cpu.poll(); pc = cpu.r32(0x11012a9au32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x11012b1e => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.edi); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.r32(0x11027718u32)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x25cu32); cpu.edi = v; }
  pc = 0x110130b2; continue;
 }
 0x11012b3a => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.edi, 2u32); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.r32(0x11027718u32)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x2a2u32); cpu.edi = v; }
  pc = 0x110130b2; continue;
 }
 0x11012b57 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.edi); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.r32(0x11027718u32)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x32eu32); cpu.edi = v; }
  pc = 0x110130b2; continue;
 }
 0x11012b73 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.edi, 2u32); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.r32(0x11027718u32)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x3a6u32); cpu.edi = v; }
  pc = 0x110130b2; continue;
 }
 0x11012b90 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11027718u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4aau32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11012bae); f_110129e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012bb6 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x76cu32); cpu.eax = v; }
  { let v: u32 = 0x64u32; cpu.ecx = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x1u32; cpu.eax = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012be0); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012be8 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11012c08; continue; }
  pc = 0x11012bee; continue;
 }
 0x11012bee => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11012bfe); f_11013120(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110130b2; continue; }
  pc = 0x11012c08; continue;
 }
 0x11012c08 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11012c23); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012c2b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11027bcfu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11012c41); f_110129e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012c49 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0xau32); }
  if (cpu.sf == cpu.of) { pc = 0x11012c58; continue; }
  pc = 0x11012c54; continue;
 }
 0x11012c54 => {
  { let v: u8 = 0x20u8; cpu.w8(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11012c58; continue;
 }
 0x11012c58 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11012c72; continue; }
  pc = 0x11012c5e; continue;
 }
 0x11012c5e => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012c68); f_11013120(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110130b2; continue; }
  pc = 0x11012c72; continue;
 }
 0x11012c72 => {
  { cpu.sub32(cpu.ebx, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012c87); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012c8f => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11012caf; continue; }
  pc = 0x11012c95; continue;
 }
 0x11012c95 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11012ca5); f_11013120(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110130b2; continue; }
  pc = 0x11012caf; continue;
 }
 0x11012caf => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11012cca); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012cd2 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = 0xcu32; cpu.ecx = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x11012ceb; continue; }
  pc = 0x11012ce6; continue;
 }
 0x11012ce6 => {
  { let v: u32 = 0xcu32; cpu.ebx = v; }
  pc = 0x11012ceb; continue;
 }
 0x11012ceb => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11012d05; continue; }
  pc = 0x11012cf1; continue;
 }
 0x11012cf1 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012cfb); f_11013120(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110130b2; continue; }
  pc = 0x11012d05; continue;
 }
 0x11012d05 => {
  { cpu.sub32(cpu.ebx, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012d1a); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012d22 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11012d43; continue; }
  pc = 0x11012d2f; continue;
 }
 0x11012d2f => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012d39); f_11013120(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110130b2; continue; }
  pc = 0x11012d43; continue;
 }
 0x11012d43 => {
  { cpu.sub32(cpu.ebx, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { cpu.sub32(cpu.ebx, 0x64u32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx & 0x1u32; cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012d63); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012d6b => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11012d8c; continue; }
  pc = 0x11012d78; continue;
 }
 0x11012d78 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012d82); f_11013120(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110130b2; continue; }
  pc = 0x11012d8c; continue;
 }
 0x11012d8c => {
  { cpu.sub32(cpu.ebx, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012da1); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012da9 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11012dc9; continue; }
  pc = 0x11012daf; continue;
 }
 0x11012daf => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11012dbf); f_11013120(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110130b2; continue; }
  pc = 0x11012dc9; continue;
 }
 0x11012dc9 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11012de4); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012dec => {
  { let v: u8 = 0xau8; cpu.w8(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0x0u8; cpu.w8(0xffffffe1u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110130b2; continue;
 }
 0x11012df9 => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x11012a23; continue;
 }
 0x11012e05 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = 0xcu32; cpu.ecx = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.edi); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.r32(0x11027718u32)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x496u32); cpu.edi = v; }
  pc = 0x110130b2; continue;
 }
 0x11012e2b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11027718u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4f5u32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11012e49); f_110129e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012e51 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11012e70; continue; }
  pc = 0x11012e57; continue;
 }
 0x11012e57 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11012e66); f_11013120(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110130b2; continue; }
  pc = 0x11012e70; continue;
 }
 0x11012e70 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11012e8a); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012e92 => {
  { let v: u8 = 0x9u8; cpu.w8(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0x0u8; cpu.w8(0xffffffe1u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110130b2; continue;
 }
 0x11012e9f => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11027bd8u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11012eb5); f_110129e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012ebd => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = 0x7u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x7u32); cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { let v: u32 = 0x7u32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x6u32); cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  if cpu.zf { pc = 0x11012eff; continue; }
  pc = 0x11012eeb; continue;
 }
 0x11012eeb => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012ef5); f_11013120(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110130b2; continue; }
  pc = 0x11012eff; continue;
 }
 0x11012eff => {
  { cpu.sub32(cpu.ebx, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012f14); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012f1c => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.eax)), 0x0u32); }
  if cpu.zf { pc = 0x11012f2d; continue; }
  pc = 0x11012f25; continue;
 }
 0x11012f25 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  pc = 0x11012f32; continue;
 }
 0x11012f2d => {
  { let v: u32 = 0x7u32; cpu.ebx = v; }
  pc = 0x11012f32; continue;
 }
 0x11012f32 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11012f4c; continue; }
  pc = 0x11012f38; continue;
 }
 0x11012f38 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012f42); f_11013120(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110130b2; continue; }
  pc = 0x11012f4c; continue;
 }
 0x11012f4c => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012f56); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012f5e => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11012f7e; continue; }
  pc = 0x11012f64; continue;
 }
 0x11012f64 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11012f74); f_11013120(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110130b2; continue; }
  pc = 0x11012f7e; continue;
 }
 0x11012f7e => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11012f8e); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012f96 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = 0x7u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x6u32); cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { let v: u32 = 0x7u32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x6u32); cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  if cpu.zf { pc = 0x11012fd8; continue; }
  pc = 0x11012fc4; continue;
 }
 0x11012fc4 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012fce); f_11013120(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110130b2; continue; }
  pc = 0x11012fd8; continue;
 }
 0x11012fd8 => {
  { cpu.sub32(cpu.ebx, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012fed); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012ff5 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11027718u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4c3u32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11013013); f_110129e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x1101301b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11027718u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4dcu32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11013039); f_110129e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x1101303e => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x64u32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x76cu32); cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  if cpu.zf { pc = 0x11013069; continue; }
  pc = 0x11013059; continue;
 }
 0x11013059 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11013063); f_11013120(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110130b2; continue; }
  pc = 0x11013069; continue;
 }
 0x11013069 => {
  { cpu.sub32(cpu.ebx, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1101307e); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11013083 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x76cu32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11013099); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x1101309e => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1102a744u32.wrapping_add(cpu.edx.wrapping_mul(4))); cpu.edi = v; }
  pc = 0x110130b2; continue;
 }
 0x110130ad => {
  { let v: u32 = 0x11027be1u32; cpu.edi = v; }
  pc = 0x110130b2; continue;
 }
 0x110130b2 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110130b8); f_11002f40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.esi); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if !cpu.cf { pc = 0x110130cd; continue; }
  pc = 0x110130c2; continue;
 }
 0x110130c2 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110130c8); f_11002f40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x110130d2; continue;
 }
 0x110130cd => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.esi); cpu.ebx = v; }
  pc = 0x110130d2; continue;
 }
 0x110130d2 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110130dd); f_11003200(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.ebx); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_add(cpu.ebx); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x110130ea; continue;
 }
 0x110130ea => {
  { let v: u32 = cpu.inc32(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  pc = 0x110130f0; continue;
 }
 0x110130f0 => {
  { cpu.sub32(cpu.esi, cpu.r32(0xcu32.wrapping_add(cpu.ebp))); }
  if !cpu.cf { pc = 0x11013101; continue; }
  pc = 0x110130f5; continue;
 }
 0x110130f5 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if !cpu.zf { cpu.poll(); pc = 0x110129fb; continue; }
  pc = 0x11013101; continue;
 }
 0x11013101 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 0x0u8); }
  if cpu.zf { pc = 0x11013113; continue; }
  pc = 0x1101310f; continue;
 }
 0x1101310f => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11013116; continue;
 }
 0x11013113 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.esi); cpu.eax = v; }
  pc = 0x11013116; continue;
 }
 0x11013116 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11012a45(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11012a45); }
 let mut pc: u32 = 0x11012a45;
 loop { match pc {
 0x110129fb => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x25u8); }
  if cpu.zf { pc = 0x11012a12; continue; }
  pc = 0x11012a04; continue;
 }
 0x11012a04 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110130ea; continue;
 }
 0x11012a12 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x11027bccu32; cpu.esi = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { cpu.movs(2, false); }
  { cpu.movs(1, false); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x11012a23; continue;
 }
 0x11012a23 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edx)) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xffffffdbu32); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x54u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110130b2; continue; }
  pc = 0x11012a38; continue;
 }
 0x11012a38 => {
  { let v: u8 = cpu.r8(0x11012a45u32.wrapping_add(cpu.ecx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  cpu.poll(); pc = cpu.r32(0x11012a9au32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x11012a45 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) & (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.pop(); }
  { cpu.push(0x2b); }
  { let v: u32 = cpu.sbb32(cpu.eax, 0x1cu32); cpu.eax = v; }
  { let v: u32 = cpu.sbb32(cpu.ebx, cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.ebx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), (cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { cpu.push(0x2b); }
  { let v: u32 = cpu.adc32(cpu.eax, 0x11121314u32); cpu.eax = v; }
  { let v: u8 = cpu.adc8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ecx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ecx | cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax | 0xb00000cu32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)).wrapping_add((cpu.ecx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = cpu.r8(0x2030004u32).wrapping_add((cpu.eax as u8)); cpu.w8(0x2030004u32, v); }
  { let v: u32 = cpu.r32(0x3e110130u32.wrapping_add(cpu.edx)).wrapping_add(cpu.esi); cpu.w32(0x3e110130u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.xor8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.adc32(cpu.ebp, cpu.esi); cpu.ebp = v; }
  cpu.unimplemented(0x11012aa3, "Das");
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.unimplemented(0x11012aa7, "Das");
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.sbb8((cpu.eax as u8), 0x2fu8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let a = cpu.edx; let b = cpu.eax; { let v: u32 = b; cpu.edx = v; } { let v: u32 = a; cpu.eax = v; } }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebp.wrapping_sub(cpu.r32(0x0u32.wrapping_add(cpu.esi))); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax.wrapping_add(0xec11012eu32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(0x2d6b1101u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = ((cpu.ecx >> 8) as u8) & cpu.r8(0x2b571101u32); cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u8 = cpu.sub8((cpu.eax as u8), 0x1u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.adc32(cpu.eax, cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.r32(0x1e11012bu32.wrapping_add(cpu.eax)), cpu.edx); cpu.w32(0x1e11012bu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.r32(0x83110130u32.wrapping_add(cpu.esi)), cpu.ebx); cpu.w32(0x83110130u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = cpu.xor8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.adc32(cpu.r32(0x0u32.wrapping_add(cpu.ebx)), cpu.ebx); cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.xor8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.adc32(cpu.r32(0xb211012fu32.wrapping_add(cpu.esi)), cpu.edx); cpu.w32(0xb211012fu32.wrapping_add(cpu.esi), v); }
  { let v: u8 = cpu.xor8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.adc32(cpu.r32(0x9f11012eu32.wrapping_add(cpu.ebp)), cpu.edi); cpu.w32(0x9f11012eu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.cf = true; }
  { let v: u32 = cpu.eax.wrapping_sub(0x2da91101u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.shr8(cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1))), (cpu.ecx & 0xff)); cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.adc32(cpu.r32(0x2b11012cu32.wrapping_add(cpu.edi)), cpu.ecx); cpu.w32(0x2b11012cu32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.sub8((cpu.eax as u8), 0x1u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.adc32(cpu.r32(0x7311012bu32.wrapping_add(cpu.esi)), cpu.esi); cpu.w32(0x7311012bu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.r32(0x0u32.wrapping_add(cpu.edx)), cpu.edi); cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.r32(0x8b110130u32.wrapping_add(cpu.ebp)), cpu.ebp); cpu.w32(0x8b110130u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0x8bu8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.sf { pc = 0x11012b3c; continue; }
  pc = 0x11012b24; continue;
 }
 0x11012b1e => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  pc = 0x11012b24; continue;
 }
 0x11012b24 => {
  { let v: u32 = cpu.edi.wrapping_add(cpu.edi); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.r32(0x11027718u32)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x25cu32); cpu.edi = v; }
  pc = 0x110130b2; continue;
 }
 0x11012b3a => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  pc = 0x11012b40; continue;
 }
 0x11012b3c => {
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0x8bu8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.sf { pc = 0x11012b58; continue; }
  pc = 0x11012b40; continue;
 }
 0x11012b40 => {
  { let v: u32 = cpu.shl32(cpu.edi, 2u32); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.r32(0x11027718u32)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x2a2u32); cpu.edi = v; }
  pc = 0x110130b2; continue;
 }
 0x11012b57 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  pc = 0x11012b5d; continue;
 }
 0x11012b58 => {
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0x8bu8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.sf { pc = 0x11012b6d; continue; }
  pc = 0x11012b5d; continue;
 }
 0x11012b5d => {
  { let v: u32 = cpu.edi.wrapping_add(cpu.edi); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.r32(0x11027718u32)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x32eu32); cpu.edi = v; }
  pc = 0x110130b2; continue;
 }
 0x11012b6d => {
  { let v: u8 = cpu.add8((cpu.ecx as u8), ((cpu.ecx >> 8) as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  cpu.unimplemented(0x11012b6f, "Aas");
  { let v: u32 = cpu.add32(cpu.eax, 0x458b0000u32); cpu.eax = v; }
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0x8bu8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.sf { pc = 0x11012b89; continue; }
  pc = 0x11012b79; continue;
 }
 0x11012b73 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  pc = 0x11012b79; continue;
 }
 0x11012b79 => {
  { let v: u32 = cpu.shl32(cpu.edi, 2u32); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.r32(0x11027718u32)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x3a6u32); cpu.edi = v; }
  pc = 0x110130b2; continue;
 }
 0x11012b89 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x110130b2; continue;
 }
 0x11012b90 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11027718u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4aau32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11012bae); f_110129e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012bb6 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x76cu32); cpu.eax = v; }
  { let v: u32 = 0x64u32; cpu.ecx = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x1u32; cpu.eax = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012be0); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012be8 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11012c08; continue; }
  pc = 0x11012bee; continue;
 }
 0x11012bee => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11012bfe); f_11013120(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110130b2; continue; }
  pc = 0x11012c08; continue;
 }
 0x11012c08 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11012c23); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012c2b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11027bcfu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11012c41); f_110129e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012c49 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0xau32); }
  if (cpu.sf == cpu.of) { pc = 0x11012c58; continue; }
  pc = 0x11012c54; continue;
 }
 0x11012c54 => {
  { let v: u8 = 0x20u8; cpu.w8(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11012c58; continue;
 }
 0x11012c58 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11012c72; continue; }
  pc = 0x11012c5e; continue;
 }
 0x11012c5e => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012c68); f_11013120(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110130b2; continue; }
  pc = 0x11012c72; continue;
 }
 0x11012c72 => {
  { cpu.sub32(cpu.ebx, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012c87); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012c8f => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11012caf; continue; }
  pc = 0x11012c95; continue;
 }
 0x11012c95 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11012ca5); f_11013120(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110130b2; continue; }
  pc = 0x11012caf; continue;
 }
 0x11012caf => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11012cca); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012cd2 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = 0xcu32; cpu.ecx = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x11012ceb; continue; }
  pc = 0x11012ce6; continue;
 }
 0x11012ce6 => {
  { let v: u32 = 0xcu32; cpu.ebx = v; }
  pc = 0x11012ceb; continue;
 }
 0x11012ceb => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11012d05; continue; }
  pc = 0x11012cf1; continue;
 }
 0x11012cf1 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012cfb); f_11013120(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110130b2; continue; }
  pc = 0x11012d05; continue;
 }
 0x11012d05 => {
  { cpu.sub32(cpu.ebx, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012d1a); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012d22 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11012d43; continue; }
  pc = 0x11012d2f; continue;
 }
 0x11012d2f => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012d39); f_11013120(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110130b2; continue; }
  pc = 0x11012d43; continue;
 }
 0x11012d43 => {
  { cpu.sub32(cpu.ebx, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { cpu.sub32(cpu.ebx, 0x64u32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx & 0x1u32; cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012d63); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012d6b => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11012d8c; continue; }
  pc = 0x11012d78; continue;
 }
 0x11012d78 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012d82); f_11013120(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110130b2; continue; }
  pc = 0x11012d8c; continue;
 }
 0x11012d8c => {
  { cpu.sub32(cpu.ebx, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012da1); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012da9 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11012dc9; continue; }
  pc = 0x11012daf; continue;
 }
 0x11012daf => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11012dbf); f_11013120(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110130b2; continue; }
  pc = 0x11012dc9; continue;
 }
 0x11012dc9 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11012de4); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012dec => {
  { let v: u8 = 0xau8; cpu.w8(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0x0u8; cpu.w8(0xffffffe1u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110130b2; continue;
 }
 0x11012df9 => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x11012a23; continue;
 }
 0x11012e05 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = 0xcu32; cpu.ecx = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.edi); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.r32(0x11027718u32)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x496u32); cpu.edi = v; }
  pc = 0x110130b2; continue;
 }
 0x11012e2b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11027718u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4f5u32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11012e49); f_110129e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012e51 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11012e70; continue; }
  pc = 0x11012e57; continue;
 }
 0x11012e57 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11012e66); f_11013120(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110130b2; continue; }
  pc = 0x11012e70; continue;
 }
 0x11012e70 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11012e8a); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012e92 => {
  { let v: u8 = 0x9u8; cpu.w8(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0x0u8; cpu.w8(0xffffffe1u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110130b2; continue;
 }
 0x11012e9f => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11027bd8u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11012eb5); f_110129e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012ebd => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = 0x7u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x7u32); cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { let v: u32 = 0x7u32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x6u32); cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  if cpu.zf { pc = 0x11012eff; continue; }
  pc = 0x11012eeb; continue;
 }
 0x11012eeb => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012ef5); f_11013120(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110130b2; continue; }
  pc = 0x11012eff; continue;
 }
 0x11012eff => {
  { cpu.sub32(cpu.ebx, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012f14); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012f1c => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.eax)), 0x0u32); }
  if cpu.zf { pc = 0x11012f2d; continue; }
  pc = 0x11012f25; continue;
 }
 0x11012f25 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  pc = 0x11012f32; continue;
 }
 0x11012f2d => {
  { let v: u32 = 0x7u32; cpu.ebx = v; }
  pc = 0x11012f32; continue;
 }
 0x11012f32 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11012f4c; continue; }
  pc = 0x11012f38; continue;
 }
 0x11012f38 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012f42); f_11013120(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110130b2; continue; }
  pc = 0x11012f4c; continue;
 }
 0x11012f4c => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012f56); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012f5e => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11012f7e; continue; }
  pc = 0x11012f64; continue;
 }
 0x11012f64 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11012f74); f_11013120(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110130b2; continue; }
  pc = 0x11012f7e; continue;
 }
 0x11012f7e => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11012f8e); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012f96 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = 0x7u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x6u32); cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { let v: u32 = 0x7u32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x6u32); cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  if cpu.zf { pc = 0x11012fd8; continue; }
  pc = 0x11012fc4; continue;
 }
 0x11012fc4 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012fce); f_11013120(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110130b2; continue; }
  pc = 0x11012fd8; continue;
 }
 0x11012fd8 => {
  { cpu.sub32(cpu.ebx, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012fed); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012ff5 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11027718u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4c3u32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11013013); f_110129e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x1101301b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11027718u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4dcu32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11013039); f_110129e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x1101303e => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x64u32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x76cu32); cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  if cpu.zf { pc = 0x11013069; continue; }
  pc = 0x11013059; continue;
 }
 0x11013059 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11013063); f_11013120(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110130b2; continue; }
  pc = 0x11013069; continue;
 }
 0x11013069 => {
  { cpu.sub32(cpu.ebx, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1101307e); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11013083 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x76cu32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11013099); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x1101309e => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1102a744u32.wrapping_add(cpu.edx.wrapping_mul(4))); cpu.edi = v; }
  pc = 0x110130b2; continue;
 }
 0x110130ad => {
  { let v: u32 = 0x11027be1u32; cpu.edi = v; }
  pc = 0x110130b2; continue;
 }
 0x110130b2 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110130b8); f_11002f40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.esi); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if !cpu.cf { pc = 0x110130cd; continue; }
  pc = 0x110130c2; continue;
 }
 0x110130c2 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110130c8); f_11002f40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x110130d2; continue;
 }
 0x110130cd => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.esi); cpu.ebx = v; }
  pc = 0x110130d2; continue;
 }
 0x110130d2 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110130dd); f_11003200(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.ebx); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_add(cpu.ebx); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x110130ea; continue;
 }
 0x110130ea => {
  { let v: u32 = cpu.inc32(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0xcu32.wrapping_add(cpu.ebp))); }
  if !cpu.cf { pc = 0x11013101; continue; }
  pc = 0x110130f5; continue;
 }
 0x110130f5 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if !cpu.zf { cpu.poll(); pc = 0x110129fb; continue; }
  pc = 0x11013101; continue;
 }
 0x11013101 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 0x0u8); }
  if cpu.zf { pc = 0x11013113; continue; }
  pc = 0x1101310f; continue;
 }
 0x1101310f => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11013116; continue;
 }
 0x11013113 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.esi); cpu.eax = v; }
  pc = 0x11013116; continue;
 }
 0x11013116 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11012a9a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11012a9a); }
 let mut pc: u32 = 0x11012a9a;
 loop { match pc {
 0x110129fb => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x25u8); }
  if cpu.zf { pc = 0x11012a12; continue; }
  pc = 0x11012a04; continue;
 }
 0x11012a04 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110130ea; continue;
 }
 0x11012a12 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x11027bccu32; cpu.esi = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { cpu.movs(2, false); }
  { cpu.movs(1, false); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x11012a23; continue;
 }
 0x11012a23 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edx)) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xffffffdbu32); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x54u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110130b2; continue; }
  pc = 0x11012a38; continue;
 }
 0x11012a38 => {
  { let v: u8 = cpu.r8(0x11012a45u32.wrapping_add(cpu.ecx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  cpu.poll(); pc = cpu.r32(0x11012a9au32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x11012a9a => {
  { let v: u8 = 0x30u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.xor8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.adc32(cpu.ebp, cpu.esi); cpu.ebp = v; }
  cpu.unimplemented(0x11012aa3, "Das");
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  cpu.unimplemented(0x11012aa7, "Das");
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.sbb8((cpu.eax as u8), 0x2fu8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let a = cpu.edx; let b = cpu.eax; { let v: u32 = b; cpu.edx = v; } { let v: u32 = a; cpu.eax = v; } }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebp.wrapping_sub(cpu.r32(0x0u32.wrapping_add(cpu.esi))); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax.wrapping_add(0xec11012eu32); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(0x2d6b1101u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = ((cpu.ecx >> 8) as u8) & cpu.r8(0x2b571101u32); cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u8 = cpu.sub8((cpu.eax as u8), 0x1u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.adc32(cpu.eax, cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.r32(0x1e11012bu32.wrapping_add(cpu.eax)), cpu.edx); cpu.w32(0x1e11012bu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.r32(0x83110130u32.wrapping_add(cpu.esi)), cpu.ebx); cpu.w32(0x83110130u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = cpu.xor8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.adc32(cpu.r32(0x0u32.wrapping_add(cpu.ebx)), cpu.ebx); cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.xor8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.adc32(cpu.r32(0xb211012fu32.wrapping_add(cpu.esi)), cpu.edx); cpu.w32(0xb211012fu32.wrapping_add(cpu.esi), v); }
  { let v: u8 = cpu.xor8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.adc32(cpu.r32(0x9f11012eu32.wrapping_add(cpu.ebp)), cpu.edi); cpu.w32(0x9f11012eu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.cf = true; }
  { let v: u32 = cpu.eax.wrapping_sub(0x2da91101u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.shr8(cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1))), (cpu.ecx & 0xff)); cpu.w8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.adc32(cpu.r32(0x2b11012cu32.wrapping_add(cpu.edi)), cpu.ecx); cpu.w32(0x2b11012cu32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.sub8((cpu.eax as u8), 0x1u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.adc32(cpu.r32(0x7311012bu32.wrapping_add(cpu.esi)), cpu.esi); cpu.w32(0x7311012bu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.r32(0x0u32.wrapping_add(cpu.edx)), cpu.edi); cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.r32(0x8b110130u32.wrapping_add(cpu.ebp)), cpu.ebp); cpu.w32(0x8b110130u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0x8bu8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.sf { pc = 0x11012b3c; continue; }
  pc = 0x11012b24; continue;
 }
 0x11012b1e => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  pc = 0x11012b24; continue;
 }
 0x11012b24 => {
  { let v: u32 = cpu.edi.wrapping_add(cpu.edi); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.r32(0x11027718u32)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x25cu32); cpu.edi = v; }
  pc = 0x110130b2; continue;
 }
 0x11012b3a => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  pc = 0x11012b40; continue;
 }
 0x11012b3c => {
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0x8bu8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.sf { pc = 0x11012b58; continue; }
  pc = 0x11012b40; continue;
 }
 0x11012b40 => {
  { let v: u32 = cpu.shl32(cpu.edi, 2u32); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.r32(0x11027718u32)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x2a2u32); cpu.edi = v; }
  pc = 0x110130b2; continue;
 }
 0x11012b57 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  pc = 0x11012b5d; continue;
 }
 0x11012b58 => {
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0x8bu8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.sf { pc = 0x11012b6d; continue; }
  pc = 0x11012b5d; continue;
 }
 0x11012b5d => {
  { let v: u32 = cpu.edi.wrapping_add(cpu.edi); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.r32(0x11027718u32)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x32eu32); cpu.edi = v; }
  pc = 0x110130b2; continue;
 }
 0x11012b6d => {
  { let v: u8 = cpu.add8((cpu.ecx as u8), ((cpu.ecx >> 8) as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  cpu.unimplemented(0x11012b6f, "Aas");
  { let v: u32 = cpu.add32(cpu.eax, 0x458b0000u32); cpu.eax = v; }
  { let v: u8 = cpu.adc8((cpu.eax as u8), 0x8bu8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.sf { pc = 0x11012b89; continue; }
  pc = 0x11012b79; continue;
 }
 0x11012b73 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  pc = 0x11012b79; continue;
 }
 0x11012b79 => {
  { let v: u32 = cpu.shl32(cpu.edi, 2u32); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.r32(0x11027718u32)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x3a6u32); cpu.edi = v; }
  pc = 0x110130b2; continue;
 }
 0x11012b89 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x110130b2; continue;
 }
 0x11012b90 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11027718u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4aau32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11012bae); f_110129e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012bb6 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x76cu32); cpu.eax = v; }
  { let v: u32 = 0x64u32; cpu.ecx = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x1u32; cpu.eax = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012be0); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012be8 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11012c08; continue; }
  pc = 0x11012bee; continue;
 }
 0x11012bee => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11012bfe); f_11013120(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110130b2; continue; }
  pc = 0x11012c08; continue;
 }
 0x11012c08 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11012c23); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012c2b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11027bcfu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11012c41); f_110129e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012c49 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0xau32); }
  if (cpu.sf == cpu.of) { pc = 0x11012c58; continue; }
  pc = 0x11012c54; continue;
 }
 0x11012c54 => {
  { let v: u8 = 0x20u8; cpu.w8(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11012c58; continue;
 }
 0x11012c58 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11012c72; continue; }
  pc = 0x11012c5e; continue;
 }
 0x11012c5e => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012c68); f_11013120(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110130b2; continue; }
  pc = 0x11012c72; continue;
 }
 0x11012c72 => {
  { cpu.sub32(cpu.ebx, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012c87); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012c8f => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11012caf; continue; }
  pc = 0x11012c95; continue;
 }
 0x11012c95 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11012ca5); f_11013120(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110130b2; continue; }
  pc = 0x11012caf; continue;
 }
 0x11012caf => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11012cca); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012cd2 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = 0xcu32; cpu.ecx = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x11012ceb; continue; }
  pc = 0x11012ce6; continue;
 }
 0x11012ce6 => {
  { let v: u32 = 0xcu32; cpu.ebx = v; }
  pc = 0x11012ceb; continue;
 }
 0x11012ceb => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11012d05; continue; }
  pc = 0x11012cf1; continue;
 }
 0x11012cf1 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012cfb); f_11013120(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110130b2; continue; }
  pc = 0x11012d05; continue;
 }
 0x11012d05 => {
  { cpu.sub32(cpu.ebx, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012d1a); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012d22 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11012d43; continue; }
  pc = 0x11012d2f; continue;
 }
 0x11012d2f => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012d39); f_11013120(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110130b2; continue; }
  pc = 0x11012d43; continue;
 }
 0x11012d43 => {
  { cpu.sub32(cpu.ebx, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { cpu.sub32(cpu.ebx, 0x64u32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx & 0x1u32; cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012d63); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012d6b => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11012d8c; continue; }
  pc = 0x11012d78; continue;
 }
 0x11012d78 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012d82); f_11013120(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110130b2; continue; }
  pc = 0x11012d8c; continue;
 }
 0x11012d8c => {
  { cpu.sub32(cpu.ebx, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012da1); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012da9 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11012dc9; continue; }
  pc = 0x11012daf; continue;
 }
 0x11012daf => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11012dbf); f_11013120(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110130b2; continue; }
  pc = 0x11012dc9; continue;
 }
 0x11012dc9 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11012de4); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012dec => {
  { let v: u8 = 0xau8; cpu.w8(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0x0u8; cpu.w8(0xffffffe1u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110130b2; continue;
 }
 0x11012df9 => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x11012a23; continue;
 }
 0x11012e05 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = 0xcu32; cpu.ecx = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.edi); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.r32(0x11027718u32)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x496u32); cpu.edi = v; }
  pc = 0x110130b2; continue;
 }
 0x11012e2b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11027718u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4f5u32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11012e49); f_110129e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012e51 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11012e70; continue; }
  pc = 0x11012e57; continue;
 }
 0x11012e57 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11012e66); f_11013120(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110130b2; continue; }
  pc = 0x11012e70; continue;
 }
 0x11012e70 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11012e8a); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012e92 => {
  { let v: u8 = 0x9u8; cpu.w8(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0x0u8; cpu.w8(0xffffffe1u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110130b2; continue;
 }
 0x11012e9f => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11027bd8u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11012eb5); f_110129e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012ebd => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = 0x7u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x7u32); cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { let v: u32 = 0x7u32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x6u32); cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  if cpu.zf { pc = 0x11012eff; continue; }
  pc = 0x11012eeb; continue;
 }
 0x11012eeb => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012ef5); f_11013120(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110130b2; continue; }
  pc = 0x11012eff; continue;
 }
 0x11012eff => {
  { cpu.sub32(cpu.ebx, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012f14); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012f1c => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.eax)), 0x0u32); }
  if cpu.zf { pc = 0x11012f2d; continue; }
  pc = 0x11012f25; continue;
 }
 0x11012f25 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  pc = 0x11012f32; continue;
 }
 0x11012f2d => {
  { let v: u32 = 0x7u32; cpu.ebx = v; }
  pc = 0x11012f32; continue;
 }
 0x11012f32 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11012f4c; continue; }
  pc = 0x11012f38; continue;
 }
 0x11012f38 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012f42); f_11013120(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110130b2; continue; }
  pc = 0x11012f4c; continue;
 }
 0x11012f4c => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012f56); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012f5e => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11012f7e; continue; }
  pc = 0x11012f64; continue;
 }
 0x11012f64 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11012f74); f_11013120(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110130b2; continue; }
  pc = 0x11012f7e; continue;
 }
 0x11012f7e => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11012f8e); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012f96 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = 0x7u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x6u32); cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { let v: u32 = 0x7u32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x6u32); cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  if cpu.zf { pc = 0x11012fd8; continue; }
  pc = 0x11012fc4; continue;
 }
 0x11012fc4 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012fce); f_11013120(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110130b2; continue; }
  pc = 0x11012fd8; continue;
 }
 0x11012fd8 => {
  { cpu.sub32(cpu.ebx, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11012fed); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11012ff5 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11027718u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4c3u32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11013013); f_110129e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x1101301b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11027718u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4dcu32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11013039); f_110129e0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x1101303e => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x64u32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x76cu32); cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  if cpu.zf { pc = 0x11013069; continue; }
  pc = 0x11013059; continue;
 }
 0x11013059 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11013063); f_11013120(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110130b2; continue; }
  pc = 0x11013069; continue;
 }
 0x11013069 => {
  { cpu.sub32(cpu.ebx, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1101307e); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x11013083 => {
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x76cu32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11013099); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110130b2; continue;
 }
 0x1101309e => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1102a744u32.wrapping_add(cpu.edx.wrapping_mul(4))); cpu.edi = v; }
  pc = 0x110130b2; continue;
 }
 0x110130ad => {
  { let v: u32 = 0x11027be1u32; cpu.edi = v; }
  pc = 0x110130b2; continue;
 }
 0x110130b2 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110130b8); f_11002f40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.esi); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if !cpu.cf { pc = 0x110130cd; continue; }
  pc = 0x110130c2; continue;
 }
 0x110130c2 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110130c8); f_11002f40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x110130d2; continue;
 }
 0x110130cd => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.esi); cpu.ebx = v; }
  pc = 0x110130d2; continue;
 }
 0x110130d2 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110130dd); f_11003200(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.ebx); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_add(cpu.ebx); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x110130ea; continue;
 }
 0x110130ea => {
  { let v: u32 = cpu.inc32(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0xcu32.wrapping_add(cpu.ebp))); }
  if !cpu.cf { pc = 0x11013101; continue; }
  pc = 0x110130f5; continue;
 }
 0x110130f5 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if !cpu.zf { cpu.poll(); pc = 0x110129fb; continue; }
  pc = 0x11013101; continue;
 }
 0x11013101 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 0x0u8); }
  if cpu.zf { pc = 0x11013113; continue; }
  pc = 0x1101310f; continue;
 }
 0x1101310f => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11013116; continue;
 }
 0x11013113 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.esi); cpu.eax = v; }
  pc = 0x11013116; continue;
 }
 0x11013116 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11013120(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11013120); }
 let mut pc: u32 = 0x11013120;
 loop { match pc {
 0x11013120 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.edx, 0x63u32); }
  if (cpu.cf || cpu.zf) { pc = 0x11013134; continue; }
  pc = 0x11013130; continue;
 }
 0x11013130 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11013182; continue;
 }
 0x11013134 => {
  { let v: u32 = cpu.r32(0x11027718u32); cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x559u32); cpu.ebx = v; }
  pc = 0x11013149; continue;
 }
 0x11013142 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x11013142; continue; }
  pc = 0x11013149; continue;
 }
 0x11013149 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  if !cpu.zf { cpu.poll(); pc = 0x11013142; continue; }
  pc = 0x11013150; continue;
 }
 0x11013150 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ebx)), 0x0u8); }
  if cpu.zf { pc = 0x11013180; continue; }
  pc = 0x11013155; continue;
 }
 0x11013155 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let a = cpu.edi; let b = cpu.esi; { let v: u32 = b; cpu.edi = v; } { let v: u32 = a; cpu.esi = v; } }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  pc = 0x11013182; continue;
 }
 0x11013180 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11013182; continue;
 }
 0x11013182 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11013188(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11013188); }
 let mut pc: u32 = 0x11013188;
 loop { match pc {
 0x11013188 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  pc = 0x11013194; continue;
 }
 0x11013193 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x11013194; continue;
 }
 0x11013194 => {
  { let v: u32 = cpu.r32(0x11027718u32); cpu.ebx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x156u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ecx.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x11013193; continue; }
  pc = 0x110131ad; continue;
 }
 0x110131ad => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110131b4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110131b4); }
 let mut pc: u32 = 0x110131b4;
 loop { match pc {
 0x110131b4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  pc = 0x110131c0; continue;
 }
 0x110131bf => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x110131c0; continue;
 }
 0x110131c0 => {
  { let v: u32 = cpu.r32(0x11027718u32); cpu.ebx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x15au32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ecx.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x110131bf; continue; }
  pc = 0x110131d9; continue;
 }
 0x110131d9 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110131e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110131e0); }
 let mut pc: u32 = 0x110131e0;
 loop { match pc {
 0x110131e0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11027718u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x1a4u32.wrapping_add(cpu.eax)); cpu.push(0x110131fa); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11013200(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11013200); }
 let mut pc: u32 = 0x11013200;
 loop { match pc {
 0x11013200 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x11013210; continue; }
  pc = 0x1101320b; continue;
 }
 0x1101320b => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11013210 => {
  { let v: u32 = cpu.and32(cpu.eax, 0xffu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11027718u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x156u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1))) as u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11013228(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11013228); }
 let mut pc: u32 = 0x11013228;
 loop { match pc {
 0x11013228 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x11013238; continue; }
  pc = 0x11013233; continue;
 }
 0x11013233 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11013238 => {
  { let v: u32 = cpu.and32(cpu.eax, 0xffu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11027718u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x15au32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1))) as u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11013250(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11013250); }
 let mut pc: u32 = 0x11013250;
 loop { match pc {
 0x11013250 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1101325e; continue; }
  pc = 0x1101325a; continue;
 }
 0x1101325a => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1101325e => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if !cpu.zf { pc = 0x11013267; continue; }
  pc = 0x11013263; continue;
 }
 0x11013263 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11013267 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x11013272; continue; }
  pc = 0x1101326d; continue;
 }
 0x1101326d => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11013272 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1101327c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1101327c); }
 let mut pc: u32 = 0x1101327c;
 loop { match pc {
 0x1101327c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1101328d; continue; }
  pc = 0x11013289; continue;
 }
 0x11013289 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1101328d => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x11013298; continue; }
  pc = 0x11013293; continue;
 }
 0x11013293 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11013298 => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x110132a3; continue; }
  pc = 0x1101329c; continue;
 }
 0x1101329c => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x110132a3; continue;
 }
 0x110132a3 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if !cpu.zf { pc = 0x110132ac; continue; }
  pc = 0x110132a8; continue;
 }
 0x110132a8 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110132ac => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110132b4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110132b4); }
 let mut pc: u32 = 0x110132b4;
 loop { match pc {
 0x110132b4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110132c5; continue; }
  pc = 0x110132c1; continue;
 }
 0x110132c1 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110132c5 => {
  { cpu.and8(((cpu.edx >> 8) as u8), 0xffu8); }
  if cpu.zf { pc = 0x110132cf; continue; }
  pc = 0x110132ca; continue;
 }
 0x110132ca => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110132cf => {
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110132d8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110132d8); }
 let mut pc: u32 = 0x110132d8;
 loop { match pc {
 0x110132d8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x110132f5; continue;
 }
 0x110132ea => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) as u32; cpu.esi = v; }
  { let v: u16 = (cpu.esi as u16); cpu.w16(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x2u32); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  pc = 0x110132f5; continue;
 }
 0x110132f5 => {
  { cpu.sub32(cpu.ebx, cpu.edx); }
  if (cpu.cf || cpu.zf) { pc = 0x110132fe; continue; }
  pc = 0x110132f9; continue;
 }
 0x110132f9 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if !cpu.zf { cpu.poll(); pc = 0x110132ea; continue; }
  pc = 0x110132fe; continue;
 }
 0x110132fe => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.cf || cpu.zf) { pc = 0x11013309; continue; }
  pc = 0x11013304; continue;
 }
 0x11013304 => {
  { let v: u16 = 0x0u16; cpu.w16(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x11013309; continue;
 }
 0x11013309 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11013310(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11013310); }
 let mut pc: u32 = 0x11013310;
 loop { match pc {
 0x11013310 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x11013336; continue;
 }
 0x11013322 => {
  { cpu.and8(cpu.r8(0x1u32.wrapping_add(cpu.eax)), 0xffu8); }
  if cpu.zf { pc = 0x1101332d; continue; }
  pc = 0x11013328; continue;
 }
 0x11013328 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x11013349; continue;
 }
 0x1101332d => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  pc = 0x11013336; continue;
 }
 0x11013336 => {
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (cpu.cf || cpu.zf) { pc = 0x11013340; continue; }
  pc = 0x1101333a; continue;
 }
 0x1101333a => {
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.eax)), 0x0u16); }
  if !cpu.zf { cpu.poll(); pc = 0x11013322; continue; }
  pc = 0x11013340; continue;
 }
 0x11013340 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.cf || cpu.zf) { pc = 0x11013349; continue; }
  pc = 0x11013346; continue;
 }
 0x11013346 => {
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x11013349; continue;
 }
 0x11013349 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11013350(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11013350); }
 let mut pc: u32 = 0x11013350;
 loop { match pc {
 0x11013350 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x11013363; continue; }
  pc = 0x1101335b; continue;
 }
 0x1101335b => {
  { let v: u32 = 0x11027be4u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11013363 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ebx)), 0x0u8); }
  if cpu.zf { pc = 0x11013391; continue; }
  pc = 0x11013368; continue;
 }
 0x11013368 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x11027be6u32; cpu.edx = v; }
  pc = 0x1101336f; continue;
 }
 0x1101336f => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), cpu.r8(0x0u32.wrapping_add(cpu.edx))); }
  if !cpu.zf { pc = 0x1101338b; continue; }
  pc = 0x11013375; continue;
 }
 0x11013375 => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x11013391; continue; }
  pc = 0x11013379; continue;
 }
 0x11013379 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), cpu.r8(0x1u32.wrapping_add(cpu.edx))); }
  if !cpu.zf { pc = 0x1101338b; continue; }
  pc = 0x11013381; continue;
 }
 0x11013381 => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x2u32); cpu.edx = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x1101336f; continue; }
  pc = 0x1101338b; continue;
 }
 0x1101338b => {
  if cpu.zf { pc = 0x11013391; continue; }
  pc = 0x1101338d; continue;
 }
 0x1101338d => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11013393; continue;
 }
 0x11013391 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x11013393; continue;
 }
 0x11013393 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11013398(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11013398); }
 let mut pc: u32 = 0x11013398;
 loop { match pc {
 0x11013398 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  pc = 0x110133a1; continue;
 }
 0x110133a1 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), cpu.r8(0x0u32.wrapping_add(cpu.edx))); }
  if !cpu.zf { pc = 0x110133bd; continue; }
  pc = 0x110133a7; continue;
 }
 0x110133a7 => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110133bd; continue; }
  pc = 0x110133ab; continue;
 }
 0x110133ab => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), cpu.r8(0x1u32.wrapping_add(cpu.edx))); }
  if !cpu.zf { pc = 0x110133bd; continue; }
  pc = 0x110133b3; continue;
 }
 0x110133b3 => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x2u32); cpu.edx = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x110133a1; continue; }
  pc = 0x110133bd; continue;
 }
 0x110133bd => {
  { let v: u8 = (!cpu.zf) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.edx as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110133c8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110133c8); }
 let mut pc: u32 = 0x110133c8;
 loop { match pc {
 0x110133c8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffe4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.esi = v; }
  pc = 0x11013825; continue;
 }
 0x110133de => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x25u8); }
  if cpu.zf { pc = 0x110133f5; continue; }
  pc = 0x110133e7; continue;
 }
 0x110133e7 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1101381f; continue;
 }
 0x110133f5 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x11027be8u32; cpu.esi = v; }
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { cpu.movs(2, false); }
  { cpu.movs(1, false); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edx)) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xffffffdbu32); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x54u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110137ec; continue; }
  pc = 0x1101341b; continue;
 }
 0x1101341b => {
  { let v: u8 = cpu.r8(0x11013428u32.wrapping_add(cpu.ecx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  cpu.poll(); pc = cpu.r32(0x1101347du32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x110134d9 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.edi); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.r32(0x11027718u32)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x25cu32); cpu.edi = v; }
  pc = 0x110137ec; continue;
 }
 0x110134f5 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.edi, 2u32); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.r32(0x11027718u32)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x2a2u32); cpu.edi = v; }
  pc = 0x110137ec; continue;
 }
 0x11013512 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.edi); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.r32(0x11027718u32)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x32eu32); cpu.edi = v; }
  pc = 0x110137ec; continue;
 }
 0x1101352e => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.edi, 2u32); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.r32(0x11027718u32)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x3a6u32); cpu.edi = v; }
  pc = 0x110137ec; continue;
 }
 0x1101354b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11027718u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4aau32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11013569); f_110133c8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x110137ec; continue;
 }
 0x11013571 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1101358c); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110137ec; continue;
 }
 0x11013594 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110135af); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110137ec; continue;
 }
 0x110135b7 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = 0xcu32; cpu.ecx = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x110135d0; continue; }
  pc = 0x110135cb; continue;
 }
 0x110135cb => {
  { let v: u32 = 0xcu32; cpu.ebx = v; }
  pc = 0x110135d0; continue;
 }
 0x110135d0 => {
  { cpu.sub32(cpu.ebx, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x1u32; cpu.eax = v; }
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110135e5); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110137ec; continue;
 }
 0x110135ed => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ecx)); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x1u32; cpu.eax = v; }
  { cpu.sub32(cpu.ebx, 0x64u32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11013614); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110137ec; continue;
 }
 0x1101361c => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x1u32; cpu.eax = v; }
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11013638); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110137ec; continue;
 }
 0x11013640 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1101365b); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110137ec; continue;
 }
 0x11013663 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = 0xcu32; cpu.ecx = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.edi); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.r32(0x11027718u32)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x496u32); cpu.edi = v; }
  pc = 0x110137ec; continue;
 }
 0x11013689 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110136a3); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110137ec; continue;
 }
 0x110136ab => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x7u32); cpu.eax = v; }
  { let v: u32 = 0x7u32; cpu.ecx = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x6u32); cpu.eax = v; }
  { let v: u32 = 0x7u32; cpu.ecx = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x1u32; cpu.eax = v; }
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110136e8); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110137ec; continue;
 }
 0x110136f0 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11013700); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110137ec; continue;
 }
 0x11013708 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x6u32); cpu.eax = v; }
  { let v: u32 = 0x7u32; cpu.ecx = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x6u32); cpu.eax = v; }
  { let v: u32 = 0x7u32; cpu.ecx = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x1u32; cpu.eax = v; }
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11013745); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110137ec; continue;
 }
 0x1101374d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11027718u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4c3u32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1101376b); f_110133c8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x110137ec; continue;
 }
 0x11013770 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11027718u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4dcu32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1101378e); f_110133c8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x110137ec; continue;
 }
 0x11013793 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = 0x64u32; cpu.ecx = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x1u32; cpu.eax = v; }
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110137b8); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110137ec; continue;
 }
 0x110137bd => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x76cu32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110137d3); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110137ec; continue;
 }
 0x110137d8 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1102a744u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.edi = v; }
  pc = 0x110137ec; continue;
 }
 0x110137e7 => {
  { let v: u32 = 0x11027bebu32; cpu.edi = v; }
  pc = 0x110137ec; continue;
 }
 0x110137ec => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110137f2); f_11002f40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.esi); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if !cpu.cf { pc = 0x11013807; continue; }
  pc = 0x110137fc; continue;
 }
 0x110137fc => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11013802); f_11002f40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x1101380c; continue;
 }
 0x11013807 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.esi); cpu.ebx = v; }
  pc = 0x1101380c; continue;
 }
 0x1101380c => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11013817); f_11003200(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.ebx); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_add(cpu.ebx); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1101381f; continue;
 }
 0x1101381f => {
  { let v: u32 = cpu.inc32(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  pc = 0x11013825; continue;
 }
 0x11013825 => {
  { cpu.sub32(cpu.esi, cpu.r32(0xcu32.wrapping_add(cpu.ebp))); }
  if !cpu.cf { pc = 0x11013836; continue; }
  pc = 0x1101382a; continue;
 }
 0x1101382a => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if !cpu.zf { cpu.poll(); pc = 0x110133de; continue; }
  pc = 0x11013836; continue;
 }
 0x11013836 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 0x0u8); }
  if cpu.zf { pc = 0x11013848; continue; }
  pc = 0x11013844; continue;
 }
 0x11013844 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1101384b; continue;
 }
 0x11013848 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.esi); cpu.eax = v; }
  pc = 0x1101384b; continue;
 }
 0x1101384b => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11013428(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11013428); }
 let mut pc: u32 = 0x11013428;
 loop { match pc {
 0x110133de => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0x25u8); }
  if cpu.zf { pc = 0x110133f5; continue; }
  pc = 0x110133e7; continue;
 }
 0x110133e7 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1101381f; continue;
 }
 0x110133f5 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x11027be8u32; cpu.esi = v; }
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { cpu.movs(2, false); }
  { cpu.movs(1, false); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edx)) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xffffffdbu32); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x54u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x110137ec; continue; }
  pc = 0x1101341b; continue;
 }
 0x1101341b => {
  { let v: u8 = cpu.r8(0x11013428u32.wrapping_add(cpu.ecx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  cpu.poll(); pc = cpu.r32(0x1101347du32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x11013428 => {
  { cpu.push(0x2b); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x14u32).wrapping_add((cpu.edx as u8)); cpu.w8(0x14u32, v); }
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.adc32(cpu.edx, cpu.r32(0x0u32.wrapping_add(cpu.edx))); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)).wrapping_add((cpu.ecx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)).wrapping_add((cpu.ecx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax | 0xb0cu32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = (cpu.ecx as u8) | cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)) | (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x40000u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.add8((cpu.eax as u8), cpu.r8(0x0u32.wrapping_add(cpu.ecx))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.unimplemented(0x1101347d, "In");
  cpu.unimplemented(0x1101347e, "Aaa");
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let a = cpu.ebx; let b = cpu.eax; { let v: u32 = b; cpu.ebx = v; } { let v: u32 = a; cpu.eax = v; } }
  cpu.unimplemented(0x11013482, "Aaa");
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  cpu.unimplemented(0x11013486, "Aaa");
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  cpu.unimplemented(0x1101348d, "Arpl");
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.sbb8((cpu.eax as u8), 0x36u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  cpu.unimplemented(0x11013495, "In");
  { let v: u32 = cpu.eax ^ 0x35711101u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.eax ^ 0x35121101u32; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.fnstenv(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1))); }
  { let v: u32 = cpu.adc32(cpu.eax, cpu.ebx); cpu.eax = v; }
  cpu.unimplemented(0x110134aa, "Aaa");
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x70110137u32; cpu.ebp = v; }
  cpu.unimplemented(0x110134b2, "Aaa");
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)) | ((cpu.edx >> 8) as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.stos(4, false); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = 0x35u8; cpu.ebx = (cpu.ebx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let a = cpu.esp; let b = cpu.eax; { let v: u32 = b; cpu.esp = v; } { let v: u32 = a; cpu.eax = v; } }
  { let v: u32 = cpu.eax ^ 0x352e1101u32; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.cf = !cpu.cf; }
  { let v: u8 = cpu.xor8((cpu.eax as u8), 0x1u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.adc32(cpu.edi, cpu.esp); cpu.edi = v; }
  cpu.unimplemented(0x110134d6, "Aaa");
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x110134d9; continue;
 }
 0x110134d9 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.edi); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.r32(0x11027718u32)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x25cu32); cpu.edi = v; }
  pc = 0x110137ec; continue;
 }
 0x110134f5 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.edi, 2u32); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.r32(0x11027718u32)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x2a2u32); cpu.edi = v; }
  pc = 0x110137ec; continue;
 }
 0x11013512 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.edi); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.r32(0x11027718u32)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x32eu32); cpu.edi = v; }
  pc = 0x110137ec; continue;
 }
 0x1101352e => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.edi, 2u32); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.r32(0x11027718u32)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x3a6u32); cpu.edi = v; }
  pc = 0x110137ec; continue;
 }
 0x1101354b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11027718u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4aau32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11013569); f_110133c8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x110137ec; continue;
 }
 0x11013571 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1101358c); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110137ec; continue;
 }
 0x11013594 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110135af); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110137ec; continue;
 }
 0x110135b7 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = 0xcu32; cpu.ecx = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x110135d0; continue; }
  pc = 0x110135cb; continue;
 }
 0x110135cb => {
  { let v: u32 = 0xcu32; cpu.ebx = v; }
  pc = 0x110135d0; continue;
 }
 0x110135d0 => {
  { cpu.sub32(cpu.ebx, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x1u32; cpu.eax = v; }
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110135e5); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110137ec; continue;
 }
 0x110135ed => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ecx)); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x1u32; cpu.eax = v; }
  { cpu.sub32(cpu.ebx, 0x64u32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11013614); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110137ec; continue;
 }
 0x1101361c => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x1u32; cpu.eax = v; }
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11013638); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110137ec; continue;
 }
 0x11013640 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1101365b); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110137ec; continue;
 }
 0x11013663 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = 0xcu32; cpu.ecx = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.edi); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edi.wrapping_mul(4)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.r32(0x11027718u32)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x496u32); cpu.edi = v; }
  pc = 0x110137ec; continue;
 }
 0x11013689 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110136a3); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110137ec; continue;
 }
 0x110136ab => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x7u32); cpu.eax = v; }
  { let v: u32 = 0x7u32; cpu.ecx = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x6u32); cpu.eax = v; }
  { let v: u32 = 0x7u32; cpu.ecx = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x1u32; cpu.eax = v; }
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110136e8); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110137ec; continue;
 }
 0x110136f0 => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11013700); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110137ec; continue;
 }
 0x11013708 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x6u32); cpu.eax = v; }
  { let v: u32 = 0x7u32; cpu.ecx = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x6u32); cpu.eax = v; }
  { let v: u32 = 0x7u32; cpu.ecx = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x1u32; cpu.eax = v; }
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11013745); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110137ec; continue;
 }
 0x1101374d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11027718u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4c3u32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1101376b); f_110133c8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x110137ec; continue;
 }
 0x11013770 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11027718u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4dcu32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1101378e); f_110133c8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x110137ec; continue;
 }
 0x11013793 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = 0x64u32; cpu.ecx = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0xau32); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x1u32; cpu.eax = v; }
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110137b8); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110137ec; continue;
 }
 0x110137bd => {
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x76cu32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110137d3); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110137ec; continue;
 }
 0x110137d8 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1102a744u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.edi = v; }
  pc = 0x110137ec; continue;
 }
 0x110137e7 => {
  { let v: u32 = 0x11027bebu32; cpu.edi = v; }
  pc = 0x110137ec; continue;
 }
 0x110137ec => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110137f2); f_11002f40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.esi); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if !cpu.cf { pc = 0x11013807; continue; }
  pc = 0x110137fc; continue;
 }
 0x110137fc => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11013802); f_11002f40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x1101380c; continue;
 }
 0x11013807 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.esi); cpu.ebx = v; }
  pc = 0x1101380c; continue;
 }
 0x1101380c => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11013817); f_11003200(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.ebx); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_add(cpu.ebx); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1101381f; continue;
 }
 0x1101381f => {
  { let v: u32 = cpu.inc32(cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.w32(0x10u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffe4u32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0xcu32.wrapping_add(cpu.ebp))); }
  if !cpu.cf { pc = 0x11013836; continue; }
  pc = 0x1101382a; continue;
 }
 0x1101382a => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if !cpu.zf { cpu.poll(); pc = 0x110133de; continue; }
  pc = 0x11013836; continue;
 }
 0x11013836 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 0x0u8); }
  if cpu.zf { pc = 0x11013848; continue; }
  pc = 0x11013844; continue;
 }
 0x11013844 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1101384b; continue;
 }
 0x11013848 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.esi); cpu.eax = v; }
  pc = 0x1101384b; continue;
 }
 0x1101384b => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11013854(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11013854); }
 let mut pc: u32 = 0x11013854;
 loop { match pc {
 0x11013854 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  pc = 0x11013861; continue;
 }
 0x11013860 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x11013861; continue;
 }
 0x11013861 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1101386a); f_110138d0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x11013860; continue; }
  pc = 0x11013871; continue;
 }
 0x11013871 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11013878(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11013878); }
 let mut pc: u32 = 0x11013878;
 loop { match pc {
 0x11013878 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  pc = 0x11013885; continue;
 }
 0x11013884 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x11013885; continue;
 }
 0x11013885 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1101388e); f_110138f8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x11013884; continue; }
  pc = 0x11013895; continue;
 }
 0x11013895 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1101389c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1101389c); }
 let mut pc: u32 = 0x1101389c;
 loop { match pc {
 0x1101389c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110138ab); f_11002f40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0x10u32.wrapping_add(cpu.ebp))); }
  if !cpu.cf { pc = 0x110138c6; continue; }
  pc = 0x110138b5; continue;
 }
 0x110138b5 => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110138c3); f_11002b2c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x110138c6; continue;
 }
 0x110138c6 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110138d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110138d0); }
 let mut pc: u32 = 0x110138d0;
 loop { match pc {
 0x110138d0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x110138e0; continue; }
  pc = 0x110138db; continue;
 }
 0x110138db => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110138e0 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.and8(cpu.r8(0x11027975u32.wrapping_add(cpu.edx)), 0x4u8); }
  if cpu.zf { pc = 0x110138f4; continue; }
  pc = 0x110138ed; continue;
 }
 0x110138ed => {
  { let v: u32 = cpu.add32(cpu.edx, 0x20u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110138f4 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110138f8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110138f8); }
 let mut pc: u32 = 0x110138f8;
 loop { match pc {
 0x110138f8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x11013908; continue; }
  pc = 0x11013903; continue;
 }
 0x11013903 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11013908 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.and8(cpu.r8(0x11027975u32.wrapping_add(cpu.edx)), 0x8u8); }
  if cpu.zf { pc = 0x1101391c; continue; }
  pc = 0x11013915; continue;
 }
 0x11013915 => {
  { let v: u32 = cpu.add32(cpu.edx, 0xffffffe0u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1101391c => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11013920(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11013920); }
 let mut pc: u32 = 0x11013920;
 loop { match pc {
 0x11013920 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11013938; continue; }
  pc = 0x1101392a; continue;
 }
 0x1101392a => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11013930); f_11012658(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x11013938; continue; }
  pc = 0x11013934; continue;
 }
 0x11013934 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11013938 => {
  { let v: u32 = 0x1102771cu32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11013940(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11013940); }
 let mut pc: u32 = 0x11013940;
 loop { match pc {
 0x11013940 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11013983; continue; }
  pc = 0x1101394a; continue;
 }
 0x1101394a => {
  { let v: u32 = cpu.r32(0x11027718u32); cpu.eax = v; }
  { let v: u32 = 0x11027bf0u32; cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x160u32); cpu.eax = v; }
  pc = 0x11013959; continue;
 }
 0x11013959 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), cpu.r8(0x0u32.wrapping_add(cpu.edx))); }
  if !cpu.zf { pc = 0x1101397e; continue; }
  pc = 0x1101395f; continue;
 }
 0x1101395f => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x11013975; continue; }
  pc = 0x11013963; continue;
 }
 0x11013963 => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), cpu.r8(0x1u32.wrapping_add(cpu.edx))); }
  if !cpu.zf { pc = 0x1101397e; continue; }
  pc = 0x1101396b; continue;
 }
 0x1101396b => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x2u32); cpu.edx = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x11013959; continue; }
  pc = 0x11013975; continue;
 }
 0x11013975 => {
  if !cpu.zf { pc = 0x1101397e; continue; }
  pc = 0x11013977; continue;
 }
 0x11013977 => {
  { let v: u32 = 0x11002ee4u32; cpu.eax = v; }
  pc = 0x11013983; continue;
 }
 0x1101397e => {
  { let v: u32 = 0x110111a8u32; cpu.eax = v; }
  pc = 0x11013983; continue;
 }
 0x11013983 => {
  { let v: u32 = cpu.r32(0x11027718u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1a0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11013994(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11013994); }
 let mut pc: u32 = 0x11013994;
 loop { match pc {
 0x11013994 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x11027718u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x993u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110139a8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110139a8); }
 let mut pc: u32 = 0x110139a8;
 loop { match pc {
 0x110139a8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x110139ed; continue; }
  pc = 0x110139b4; continue;
 }
 0x110139b4 => {
  { let v: u32 = cpu.r32(0x11027718u32); cpu.eax = v; }
  { let v: u32 = 0x11027bf4u32; cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x160u32); cpu.eax = v; }
  pc = 0x110139c3; continue;
 }
 0x110139c3 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), cpu.r8(0x0u32.wrapping_add(cpu.edx))); }
  if !cpu.zf { pc = 0x110139e8; continue; }
  pc = 0x110139c9; continue;
 }
 0x110139c9 => {
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if cpu.zf { pc = 0x110139df; continue; }
  pc = 0x110139cd; continue;
 }
 0x110139cd => {
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), cpu.r8(0x1u32.wrapping_add(cpu.edx))); }
  if !cpu.zf { pc = 0x110139e8; continue; }
  pc = 0x110139d5; continue;
 }
 0x110139d5 => {
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x2u32); cpu.edx = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x110139c3; continue; }
  pc = 0x110139df; continue;
 }
 0x110139df => {
  if !cpu.zf { pc = 0x110139e8; continue; }
  pc = 0x110139e1; continue;
 }
 0x110139e1 => {
  { let v: u32 = 0x1101389cu32; cpu.eax = v; }
  pc = 0x110139ed; continue;
 }
 0x110139e8 => {
  { let v: u32 = 0x110112d0u32; cpu.eax = v; }
  pc = 0x110139ed; continue;
 }
 0x110139ed => {
  { let v: u32 = cpu.r32(0x11027718u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1a4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110139fc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110139fc); }
 let mut pc: u32 = 0x110139fc;
 loop { match pc {
 0x110139fc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u16 = cpu.r16(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u16 = cpu.r16(0x6u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u8 = cpu.r8(0x7u32.wrapping_add(cpu.esi)) & 0x7fu8; cpu.w8(0x7u32.wrapping_add(cpu.esi), v); }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v: u16 = cpu.shl16((cpu.ecx as u16), 1u32); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u8 = cpu.rcr8(((cpu.edx >> 8) as u8), 1u32); cpu.edx = (cpu.edx & 0xffff00ff) | ((v as u32) << 8); }
  if cpu.ecx & 0xffff == 0 { pc = 0x11013a70; continue; }
  pc = 0x11013a1c; continue;
 }
 0x11013a1c => {
  { cpu.sub16((cpu.ecx as u16), 0x7fe0u16); }
  if !cpu.cf { pc = 0x11013a7e; continue; }
  pc = 0x11013a23; continue;
 }
 0x11013a23 => {
  { cpu.fpush(1.0); }
  { let v = cpu.st(1); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0).sqrt(); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b);  }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0xfffffffeu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0x41u8; cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  {  }
  { let v: u8 = cpu.and8(((cpu.eax >> 8) as u8), cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp))); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  if cpu.zf { pc = 0x11013a43; continue; }
  pc = 0x11013a3b; continue;
 }
 0x11013a3b => {
  { let v: u8 = cpu.add8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  if cpu.sf { pc = 0x11013aa8; continue; }
  pc = 0x11013a3f; continue;
 }
 0x11013a3f => {
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v: u8 = !(cpu.edx as u8); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  pc = 0x11013a43; continue;
 }
 0x11013a43 => {
  { let v = cpu.st(1).atan2(cpu.st(0)); cpu.fpop(); cpu.set_st(0, v); }
  { let v: u8 = cpu.or8((cpu.edx as u8), (cpu.edx as u8)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x11013a5a; continue; }
  pc = 0x11013a49; continue;
 }
 0x11013a49 => {
  { let v: u16 = 0xffffu16; cpu.w16(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = (cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)) as i16 as f64); cpu.fpush(v); }
  { cpu.fpush(std::f64::consts::PI); }
  { cpu.fscale(); }
  { let v = cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0) - cpu.st(1); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x11013a5a; continue;
 }
 0x11013a5a => {
  { let v: u8 = cpu.or8(((cpu.edx >> 8) as u8), ((cpu.edx >> 8) as u8)); cpu.edx = (cpu.edx & 0xffff00ff) | ((v as u32) << 8); }
  if !cpu.sf { pc = 0x11013ae0; continue; }
  pc = 0x11013a62; continue;
 }
 0x11013a62 => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { cpu.sub8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), 0xffu8); }
  if !cpu.zf { pc = 0x11013a6e; continue; }
  pc = 0x11013a6a; continue;
 }
 0x11013a6a => {
  { cpu.fpush(std::f64::consts::PI); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x11013a6e; continue;
 }
 0x11013a6e => {
  pc = 0x11013ae0; continue;
 }
 0x11013a70 => {
  { let v: u8 = 0x0u8; cpu.edx = (cpu.edx & 0xffff00ff) | ((v as u32) << 8); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { cpu.sub8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), 0xffu8); }
  if cpu.zf { pc = 0x11013a97; continue; }
  pc = 0x11013a7a; continue;
 }
 0x11013a7a => {
  { cpu.fpush(0.0); }
  cpu.poll(); pc = 0x11013a5a; continue;
 }
 0x11013a7e => {
  if (!cpu.cf && !cpu.zf) { pc = 0x11013abd; continue; }
  pc = 0x11013a80; continue;
 }
 0x11013a80 => {
  { let v: u16 = cpu.r16(0x4u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16) | cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.or16((cpu.eax as u16), cpu.r16(0x0u32.wrapping_add(cpu.esi))); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if !cpu.zf { pc = 0x11013abd; continue; }
  pc = 0x11013a8d; continue;
 }
 0x11013a8d => {
  pc = 0x11013a8f; continue;
 }
 0x11013a8f => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { cpu.sub8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), 0xffu8); }
  if cpu.zf { cpu.poll(); pc = 0x11013a7a; continue; }
  pc = 0x11013a97; continue;
 }
 0x11013a97 => {
  { let v: u16 = 0xffffu16; cpu.w16(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = (cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)) as i16 as f64); cpu.fpush(v); }
  { cpu.fpush(std::f64::consts::PI); }
  { cpu.fscale(); }
  { let v = cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  cpu.poll(); pc = 0x11013a5a; continue;
 }
 0x11013aa8 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u16 = 0xfffeu16; cpu.w16(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = (cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)) as i16 as f64); cpu.fpush(v); }
  { cpu.fpush(std::f64::consts::PI); }
  { cpu.fscale(); }
  { let v = cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  cpu.poll(); pc = 0x11013a5a; continue;
 }
 0x11013abd => {
  { let v: u8 = cpu.r8(0x7u32.wrapping_add(cpu.esi)) | ((cpu.edx >> 8) as u8); cpu.w8(0x7u32.wrapping_add(cpu.esi), v); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.r32(0x11027c06u32); cpu.push(v); }
  { let v = cpu.r32(0x11027c02u32); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x11013add); f_110166dc(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  pc = 0x11013ae0; continue;
 }
 0x11013ae0 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11013ae5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11013ae5); }
 let mut pc: u32 = 0x11013ae5;
 loop { match pc {
 0x11013ae5 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0xffu32; cpu.push(v); }
  { let v = 0x11027c0au32; cpu.push(v); }
  cpu.push(0x11013afb); f_110139fc(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11013b00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11013b00); }
 let mut pc: u32 = 0x11013b00;
 loop { match pc {
 0x11013b00 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x11027c0fu32; cpu.push(v); }
  cpu.push(0x11013b13); f_110139fc(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11013b18(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11013b18); }
 let mut pc: u32 = 0x11013b18;
 loop { match pc {
 0x11013b18 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u16 = cpu.r16(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u16 = cpu.r16(0x8u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u8 = cpu.r8(0x9u32.wrapping_add(cpu.esi)) & 0x7fu8; cpu.w8(0x9u32.wrapping_add(cpu.esi), v); }
  { let v = cpu.rf80(0x0u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v: u16 = cpu.shl16((cpu.ecx as u16), 1u32); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u8 = cpu.rcr8(((cpu.edx >> 8) as u8), 1u32); cpu.edx = (cpu.edx & 0xffff00ff) | ((v as u32) << 8); }
  if cpu.ecx & 0xffff == 0 { pc = 0x11013b93; continue; }
  pc = 0x11013b38; continue;
 }
 0x11013b38 => {
  { cpu.sub16((cpu.ecx as u16), 0x7ffeu16); }
  if !cpu.cf { pc = 0x11013ba1; continue; }
  pc = 0x11013b3f; continue;
 }
 0x11013b3f => {
  { cpu.fpush(1.0); }
  { let v = cpu.st(1); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0).sqrt(); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b);  }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0xfffffffeu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0x41u8; cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  {  }
  { let v: u8 = cpu.and8(((cpu.eax >> 8) as u8), cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp))); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  if cpu.zf { pc = 0x11013b5f; continue; }
  pc = 0x11013b57; continue;
 }
 0x11013b57 => {
  { let v: u8 = cpu.add8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  if cpu.sf { pc = 0x11013bd2; continue; }
  pc = 0x11013b5b; continue;
 }
 0x11013b5b => {
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v: u8 = !(cpu.edx as u8); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  pc = 0x11013b5f; continue;
 }
 0x11013b5f => {
  { let v = cpu.st(1).atan2(cpu.st(0)); cpu.fpop(); cpu.set_st(0, v); }
  { let v: u8 = cpu.or8((cpu.edx as u8), (cpu.edx as u8)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x11013b76; continue; }
  pc = 0x11013b65; continue;
 }
 0x11013b65 => {
  { let v: u16 = 0xffffu16; cpu.w16(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = (cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)) as i16 as f64); cpu.fpush(v); }
  { cpu.fpush(std::f64::consts::PI); }
  { cpu.fscale(); }
  { let v = cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0) - cpu.st(1); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x11013b76; continue;
 }
 0x11013b76 => {
  { let v: u8 = cpu.or8(((cpu.edx >> 8) as u8), ((cpu.edx >> 8) as u8)); cpu.edx = (cpu.edx & 0xffff00ff) | ((v as u32) << 8); }
  if !cpu.sf { pc = 0x11013c10; continue; }
  pc = 0x11013b7e; continue;
 }
 0x11013b7e => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { cpu.sub8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), 0xffu8); }
  if !cpu.zf { pc = 0x11013c10; continue; }
  pc = 0x11013b8a; continue;
 }
 0x11013b8a => {
  { cpu.fpush(std::f64::consts::PI); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x11013c10; continue;
 }
 0x11013b93 => {
  { let v: u8 = 0x0u8; cpu.edx = (cpu.edx & 0xffff00ff) | ((v as u32) << 8); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { cpu.sub8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), 0xffu8); }
  if cpu.zf { pc = 0x11013bc1; continue; }
  pc = 0x11013b9d; continue;
 }
 0x11013b9d => {
  { cpu.fpush(0.0); }
  cpu.poll(); pc = 0x11013b76; continue;
 }
 0x11013ba1 => {
  if (!cpu.cf && !cpu.zf) { pc = 0x11013be7; continue; }
  pc = 0x11013ba3; continue;
 }
 0x11013ba3 => {
  { let v: u16 = cpu.r16(0x6u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u8 = ((cpu.eax >> 8) as u8) ^ 0x80u8; cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u16 = (cpu.eax as u16) | cpu.r16(0x4u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16) | cpu.r16(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.or16((cpu.eax as u16), cpu.r16(0x0u32.wrapping_add(cpu.esi))); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if !cpu.zf { pc = 0x11013be7; continue; }
  pc = 0x11013bb7; continue;
 }
 0x11013bb7 => {
  pc = 0x11013bb9; continue;
 }
 0x11013bb9 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { cpu.sub8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), 0xffu8); }
  if cpu.zf { cpu.poll(); pc = 0x11013b9d; continue; }
  pc = 0x11013bc1; continue;
 }
 0x11013bc1 => {
  { let v: u16 = 0xffffu16; cpu.w16(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = (cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)) as i16 as f64); cpu.fpush(v); }
  { cpu.fpush(std::f64::consts::PI); }
  { cpu.fscale(); }
  { let v = cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  cpu.poll(); pc = 0x11013b76; continue;
 }
 0x11013bd2 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u16 = 0xfffeu16; cpu.w16(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = (cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)) as i16 as f64); cpu.fpush(v); }
  { cpu.fpush(std::f64::consts::PI); }
  { cpu.fscale(); }
  { let v = cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  cpu.poll(); pc = 0x11013b76; continue;
 }
 0x11013be7 => {
  { let v: u8 = cpu.r8(0x7u32.wrapping_add(cpu.esi)) | ((cpu.edx >> 8) as u8); cpu.w8(0x7u32.wrapping_add(cpu.esi), v); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.r32(0x11027c26u32); cpu.push(v); }
  { let v = cpu.r32(0x11027c22u32); cpu.push(v); }
  { let v = cpu.r32(0x11027c1eu32); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x11013c0d); f_11016624(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  pc = 0x11013c10; continue;
 }
 0x11013c10 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11013c15(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11013c15); }
 let mut pc: u32 = 0x11013c15;
 loop { match pc {
 0x11013c15 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0xffu32; cpu.push(v); }
  { let v = 0x11027c28u32; cpu.push(v); }
  cpu.push(0x11013c2b); f_11013b18(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11013c30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11013c30); }
 let mut pc: u32 = 0x11013c30;
 loop { match pc {
 0x11013c30 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x11027c2eu32; cpu.push(v); }
  cpu.push(0x11013c43); f_11013b18(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11013c48(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11013c48); }
 let mut pc: u32 = 0x11013c48;
 loop { match pc {
 0x11013c48 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  cpu.push(0x11013c54); f_11014174(cpu);
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11013c58(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11013c58); }
 let mut pc: u32 = 0x11013c58;
 loop { match pc {
 0x11013c58 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.rf64(0x10u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u16 = cpu.r16(0x16u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u8 = (cpu.eax as u8) & 0xf0u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u16 = cpu.r16(0xeu32.wrapping_add(cpu.ebp)); cpu.ebx = (cpu.ebx & 0xffff0000) | v as u32; }
  { let v: u8 = (cpu.ebx as u8) & 0xf0u8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u16 = cpu.shl16((cpu.ebx as u16), 1u32); cpu.ebx = (cpu.ebx & 0xffff0000) | v as u32; }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  if cpu.zf { pc = 0x11013ca2; continue; }
  pc = 0x11013c74; continue;
 }
 0x11013c74 => {
  { let v: u16 = cpu.shl16((cpu.eax as u16), 1u32); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if cpu.zf { pc = 0x11013cbf; continue; }
  pc = 0x11013c79; continue;
 }
 0x11013c79 => {
  { cpu.sub16((cpu.eax as u16), 0xffe0u16); }
  if !cpu.cf { pc = 0x11013cd3; continue; }
  pc = 0x11013c7f; continue;
 }
 0x11013c7f => {
  { cpu.sub16((cpu.ebx as u16), 0xffe0u16); }
  if !cpu.cf { pc = 0x11013cbf; continue; }
  pc = 0x11013c85; continue;
 }
 0x11013c85 => {
  { let v = cpu.st(0) / cpu.st(1); cpu.set_st(1, v); cpu.fpop(); }
  cpu.push(0x11013c8c); f_11014174(cpu);
  pc = 0x11013c8c; continue;
 }
 0x11013c8c => {
  { cpu.and8(cpu.r8(0x17u32.wrapping_add(cpu.ebp)), 0x80u8); }
  if cpu.zf { pc = 0x11013d08; continue; }
  pc = 0x11013c92; continue;
 }
 0x11013c92 => {
  { cpu.fpush(std::f64::consts::PI); }
  { cpu.and8(cpu.r8(0xfu32.wrapping_add(cpu.ebp)), 0x80u8); }
  if cpu.zf { pc = 0x11013c9e; continue; }
  pc = 0x11013c9a; continue;
 }
 0x11013c9a => {
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x11013cae; continue;
 }
 0x11013c9e => {
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x11013cae; continue;
 }
 0x11013ca2 => {
  { let v: u16 = cpu.rcl16((cpu.ecx as u16), 1u32); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.shl16((cpu.eax as u16), 1u32); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if cpu.zf { pc = 0x11013ce1; continue; }
  pc = 0x11013caa; continue;
 }
 0x11013caa => {
  if cpu.cf { pc = 0x11013cb0; continue; }
  pc = 0x11013cac; continue;
 }
 0x11013cac => {
  { let v = cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x11013cae; continue;
 }
 0x11013cae => {
  pc = 0x11013d08; continue;
 }
 0x11013cb0 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { cpu.fpush(std::f64::consts::PI); }
  { let v: u16 = cpu.shr16((cpu.ecx as u16), 1u32); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  if !cpu.cf { pc = 0x11013d08; continue; }
  pc = 0x11013cbb; continue;
 }
 0x11013cbb => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x11013d08; continue;
 }
 0x11013cbf => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf80(0x11027c34u32); cpu.fpush(v); }
  { cpu.and8(cpu.r8(0xfu32.wrapping_add(cpu.ebp)), 0x80u8); }
  if cpu.zf { pc = 0x11013cd1; continue; }
  pc = 0x11013ccf; continue;
 }
 0x11013ccf => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x11013cd1; continue;
 }
 0x11013cd1 => {
  pc = 0x11013d08; continue;
 }
 0x11013cd3 => {
  { cpu.sub16((cpu.ebx as u16), 0xffe0u16); }
  if !cpu.cf { pc = 0x11013ce1; continue; }
  pc = 0x11013cd9; continue;
 }
 0x11013cd9 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { cpu.fpush(0.0); }
  cpu.poll(); pc = 0x11013c8c; continue;
 }
 0x11013ce1 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.r32(0x11027c42u32); cpu.push(v); }
  { let v = cpu.r32(0x11027c3eu32); cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11027c46u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x11013d05); f_110166dc(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  pc = 0x11013d08; continue;
 }
 0x11013d08 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11013d0c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11013d0c); }
 let mut pc: u32 = 0x11013d0c;
 loop { match pc {
 0x11013d0c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.rf80(0x14u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u16 = cpu.r16(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.r16(0x10u32.wrapping_add(cpu.ebp)); cpu.ebx = (cpu.ebx & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.shl16((cpu.ebx as u16), 1u32); cpu.ebx = (cpu.ebx & 0xffff0000) | v as u32; }
  { let v = cpu.rf80(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  if cpu.zf { pc = 0x11013d55; continue; }
  pc = 0x11013d23; continue;
 }
 0x11013d23 => {
  { let v: u16 = cpu.shl16((cpu.eax as u16), 1u32); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if cpu.zf { pc = 0x11013d72; continue; }
  pc = 0x11013d28; continue;
 }
 0x11013d28 => {
  { cpu.sub16((cpu.eax as u16), 0xfffeu16); }
  if !cpu.cf { pc = 0x11013d86; continue; }
  pc = 0x11013d2e; continue;
 }
 0x11013d2e => {
  { cpu.sub16((cpu.ebx as u16), 0xfffeu16); }
  if !cpu.cf { pc = 0x11013d72; continue; }
  pc = 0x11013d34; continue;
 }
 0x11013d34 => {
  { let v = cpu.st(0) / cpu.st(1); cpu.set_st(1, v); cpu.fpop(); }
  cpu.push(0x11013d3b); f_11014174(cpu);
  pc = 0x11013d3b; continue;
 }
 0x11013d3b => {
  { cpu.and8(cpu.r8(0x1du32.wrapping_add(cpu.ebp)), 0x80u8); }
  if cpu.zf { pc = 0x11013dc1; continue; }
  pc = 0x11013d45; continue;
 }
 0x11013d45 => {
  { cpu.fpush(std::f64::consts::PI); }
  { cpu.and8(cpu.r8(0x11u32.wrapping_add(cpu.ebp)), 0x80u8); }
  if cpu.zf { pc = 0x11013d51; continue; }
  pc = 0x11013d4d; continue;
 }
 0x11013d4d => {
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x11013d70; continue;
 }
 0x11013d51 => {
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x11013d70; continue;
 }
 0x11013d55 => {
  { let v: u16 = cpu.rcl16((cpu.ecx as u16), 1u32); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.shl16((cpu.eax as u16), 1u32); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if cpu.zf { pc = 0x11013d94; continue; }
  pc = 0x11013d5d; continue;
 }
 0x11013d5d => {
  if cpu.cf { pc = 0x11013d63; continue; }
  pc = 0x11013d5f; continue;
 }
 0x11013d5f => {
  { let v = cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x11013dc1; continue;
 }
 0x11013d63 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { cpu.fpush(std::f64::consts::PI); }
  { let v: u16 = cpu.shr16((cpu.ecx as u16), 1u32); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  if !cpu.cf { pc = 0x11013dc1; continue; }
  pc = 0x11013d6e; continue;
 }
 0x11013d6e => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x11013d70; continue;
 }
 0x11013d70 => {
  pc = 0x11013dc1; continue;
 }
 0x11013d72 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf80(0x11027c4cu32); cpu.fpush(v); }
  { cpu.and8(cpu.r8(0x11u32.wrapping_add(cpu.ebp)), 0x80u8); }
  if cpu.zf { pc = 0x11013d84; continue; }
  pc = 0x11013d82; continue;
 }
 0x11013d82 => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x11013d84; continue;
 }
 0x11013d84 => {
  pc = 0x11013dc1; continue;
 }
 0x11013d86 => {
  { cpu.sub16((cpu.ebx as u16), 0xfffeu16); }
  if !cpu.cf { pc = 0x11013d94; continue; }
  pc = 0x11013d8c; continue;
 }
 0x11013d8c => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { cpu.fpush(0.0); }
  cpu.poll(); pc = 0x11013d3b; continue;
 }
 0x11013d94 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.r32(0x11027c5eu32); cpu.push(v); }
  { let v = cpu.r32(0x11027c5au32); cpu.push(v); }
  { let v = cpu.r32(0x11027c56u32); cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11027c60u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x11013dbe); f_11016624(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  pc = 0x11013dc1; continue;
 }
 0x11013dc1 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11013dc4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11013dc4); }
 let mut pc: u32 = 0x11013dc4;
 loop { match pc {
 0x11013dc4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.rf80(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  cpu.push(0x11013dd0); f_11014174(cpu);
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11013dd4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11013dd4); }
 let mut pc: u32 = 0x11013dd4;
 loop { match pc {
 0x11013dd4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u16 = cpu.r16(0xeu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.shl16((cpu.eax as u16), 1u32); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), 0x8680u16); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11013dee; continue; }
  pc = 0x11013de7; continue;
 }
 0x11013de7 => {
  { let v: u8 = 0x8u8; cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  cpu.push(0x11013dee); f_11014efc(cpu);
  pc = 0x11013dee; continue;
 }
 0x11013dee => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11013df0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11013df0); }
 let mut pc: u32 = 0x11013df0;
 loop { match pc {
 0x11013df0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.rf80(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u16 = cpu.r16(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16) & 0x7fffu16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), 0x403fu16); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11013e0b; continue; }
  pc = 0x11013e04; continue;
 }
 0x11013e04 => {
  { let v: u8 = 0x8u8; cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  cpu.push(0x11013e0b); f_11014efc(cpu);
  pc = 0x11013e0b; continue;
 }
 0x11013e0b => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11013e10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11013e10); }
 let mut pc: u32 = 0x11013e10;
 loop { match pc {
 0x11013e10 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0xfffffffeu32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v = cpu.fstatus(); cpu.w16(0xfffffffeu32.wrapping_add(cpu.ebp), v); }
  {  }
  { let v: u32 = cpu.r16(0xfffffffeu32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11013e24(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11013e24); }
 let mut pc: u32 = 0x11013e24;
 loop { match pc {
 0x11013e24 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u16 = 0x7ff0u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16) & cpu.r16(0xeu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), 0x4340u16); }
  if !cpu.cf { pc = 0x11013e41; continue; }
  pc = 0x11013e39; continue;
 }
 0x11013e39 => {
  cpu.push(0x11013e3e); f_110142f0(cpu);
  pc = 0x11013e3e; continue;
 }
 0x11013e3e => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11013e41 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.r32(0x11027c6cu32); cpu.push(v); }
  { let v = cpu.r32(0x11027c68u32); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11027c70u32; cpu.push(v); }
  { let v = 0x5u32; cpu.push(v); }
  cpu.push(0x11013e61); f_110166dc(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.poll(); pc = 0x11013e3e; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11013e68(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11013e68); }
 let mut pc: u32 = 0x11013e68;
 loop { match pc {
 0x11013e68 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { cpu.fpush(1.0); }
  { let v: u16 = 0x7fffu16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v: u16 = (cpu.eax as u16) & cpu.r16(0xeu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { cpu.sub16((cpu.eax as u16), 0x4086u16); }
  if !cpu.cf { pc = 0x11013e99; continue; }
  pc = 0x11013e81; continue;
 }
 0x11013e81 => {
  { cpu.sub16((cpu.eax as u16), 0x3f20u16); }
  if cpu.cf { pc = 0x11013eca; continue; }
  pc = 0x11013e87; continue;
 }
 0x11013e87 => {
  cpu.push(0x11013e8c); f_110141e1(cpu);
  { cpu.fpush(1.0); }
  { let v = cpu.st(0) / cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { cpu.fscale(); }
  { let v = cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x11013e96; continue;
 }
 0x11013e96 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11013e99 => {
  if (!cpu.cf && !cpu.zf) { pc = 0x11013ea3; continue; }
  pc = 0x11013e9b; continue;
 }
 0x11013e9b => {
  { cpu.sub16(cpu.r16(0xcu32.wrapping_add(cpu.ebp)), 0x33ceu16); }
  if cpu.cf { cpu.poll(); pc = 0x11013e87; continue; }
  pc = 0x11013ea3; continue;
 }
 0x11013ea3 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.r32(0x11027e94u32); cpu.push(v); }
  { let v = cpu.r32(0x11027e90u32); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11027c74u32; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  cpu.push(0x11013ec5); f_110166dc(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.poll(); pc = 0x11013e96; continue;
 }
 0x11013eca => {
  { let v = cpu.st(0) * cpu.st(0); cpu.set_st(0, v); }
  { cpu.fscale(); }
  { let v = cpu.st(0) - cpu.st(1); cpu.set_st(1, v); cpu.fpop(); }
  cpu.poll(); pc = 0x11013e96; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11013ed4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11013ed4); }
 let mut pc: u32 = 0x11013ed4;
 loop { match pc {
 0x11013ed4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { cpu.fpush(1.0); }
  { let v: u16 = 0x7fffu16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v: u16 = (cpu.eax as u16) & cpu.r16(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v = cpu.rf80(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { cpu.sub16((cpu.eax as u16), 0x400cu16); }
  if !cpu.cf { pc = 0x11013f05; continue; }
  pc = 0x11013eed; continue;
 }
 0x11013eed => {
  { cpu.sub16((cpu.eax as u16), 0x3ff2u16); }
  if cpu.cf { pc = 0x11013f59; continue; }
  pc = 0x11013ef3; continue;
 }
 0x11013ef3 => {
  cpu.push(0x11013ef8); f_110140f4(cpu);
  { cpu.fpush(1.0); }
  { let v = cpu.st(0) / cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { cpu.fscale(); }
  { let v = cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x11013f02; continue;
 }
 0x11013f02 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11013f05 => {
  { let v: u16 = 0xffffu16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if (!cpu.cf && !cpu.zf) { pc = 0x11013f0f; continue; }
  pc = 0x11013f0b; continue;
 }
 0x11013f0b => {
  { let v: u16 = cpu.r16(0xeu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  pc = 0x11013f0f; continue;
 }
 0x11013f0f => {
  { cpu.and8(cpu.r8(0x11u32.wrapping_add(cpu.ebp)), 0x80u8); }
  if !cpu.zf { pc = 0x11013f27; continue; }
  pc = 0x11013f15; continue;
 }
 0x11013f15 => {
  { cpu.sub16((cpu.eax as u16), 0xb172u16); }
  if cpu.cf { cpu.poll(); pc = 0x11013ef3; continue; }
  pc = 0x11013f1b; continue;
 }
 0x11013f1b => {
  { let v: u32 = 0x3u32; cpu.edx = v; }
  { let v: u32 = 0x11027e98u32; cpu.ecx = v; }
  pc = 0x11013f37; continue;
 }
 0x11013f27 => {
  { cpu.sub16((cpu.eax as u16), 0xb16cu16); }
  if cpu.cf { cpu.poll(); pc = 0x11013ef3; continue; }
  pc = 0x11013f2d; continue;
 }
 0x11013f2d => {
  { let v: u32 = 0x4u32; cpu.edx = v; }
  { let v: u32 = 0x11027c7cu32; cpu.ecx = v; }
  pc = 0x11013f37; continue;
 }
 0x11013f37 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.push(v); }
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11027c86u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11013f54); f_11016624(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  cpu.poll(); pc = 0x11013f02; continue;
 }
 0x11013f59 => {
  { let v = cpu.st(0) * cpu.st(0); cpu.set_st(0, v); }
  { cpu.fscale(); }
  { let v = cpu.st(0) - cpu.st(1); cpu.set_st(1, v); cpu.fpop(); }
  cpu.poll(); pc = 0x11013f02; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11013f64(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11013f64); }
 let mut pc: u32 = 0x11013f64;
 loop { match pc {
 0x11013f64 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.rf80(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u16 = 0x7fffu16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16) & cpu.r16(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), 0x403eu16); }
  if !cpu.cf { pc = 0x11013f81; continue; }
  pc = 0x11013f79; continue;
 }
 0x11013f79 => {
  cpu.push(0x11013f7e); f_110142f0(cpu);
  pc = 0x11013f7e; continue;
 }
 0x11013f7e => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11013f81 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.r32(0x11027c90u32); cpu.push(v); }
  { let v = cpu.r32(0x11027c8cu32); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11027c96u32; cpu.push(v); }
  { let v = 0x5u32; cpu.push(v); }
  cpu.push(0x11013fa1); f_110166dc(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.poll(); pc = 0x11013f7e; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11013fa8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11013fa8); }
 let mut pc: u32 = 0x11013fa8;
 loop { match pc {
 0x11013fa8 => {
  { let v: u32 = cpu.r8(0x4u32.wrapping_add(cpu.esp)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = cpu.rol8((cpu.eax as u8), (cpu.ecx & 0xff)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11013fb4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11013fb4); }
 let mut pc: u32 = 0x11013fb4;
 loop { match pc {
 0x11013fb4 => {
  { let v: u32 = cpu.r8(0x4u32.wrapping_add(cpu.esp)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u8 = cpu.ror8((cpu.eax as u8), (cpu.ecx & 0xff)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11013fc0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11013fc0); }
 let mut pc: u32 = 0x11013fc0;
 loop { match pc {
 0x11013fc0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.esp = v; }
  {  }
  { let v = cpu.fpu_control; cpu.w16(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax & cpu.ecx; cpu.eax = v; }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  {  }
  { let v: u32 = cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)) as u32; cpu.edx = v; }
  { let v: u32 = cpu.edx & cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.edx); cpu.eax = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.fpu_control = cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)); }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11013fe8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11013fe8); }
 let mut pc: u32 = 0x11013fe8;
 loop { match pc {
 0x11013fe8 => {
  cpu.poll(); pc = cpu.r32(0x11027e20u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11013fee(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11013fee); }
 let mut pc: u32 = 0x11013fee;
 loop { match pc {
 0x11013fee => {
  cpu.poll(); pc = cpu.r32(0x11027e24u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11013ff4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11013ff4); }
 let mut pc: u32 = 0x11013ff4;
 loop { match pc {
 0x11013ff4 => {
  cpu.poll(); pc = cpu.r32(0x11027e28u32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11013ffa(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11013ffa); }
 let mut pc: u32 = 0x11013ffa;
 loop { match pc {
 0x11013ffa => {
  cpu.poll(); pc = cpu.r32(0x11027e2cu32); continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11014000(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11014000); }
 let mut pc: u32 = 0x11014000;
 loop { match pc {
 0x11014000 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.idiv32(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11014018(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11014018); }
 let mut pc: u32 = 0x11014018;
 loop { match pc {
 0x11014018 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u16 = 0x7fffu16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16) & cpu.r16(0xeu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), 0x4086u16); }
  if !cpu.cf { pc = 0x11014035; continue; }
  pc = 0x1101402d; continue;
 }
 0x1101402d => {
  cpu.push(0x11014032); f_110141e1(cpu);
  pc = 0x11014032; continue;
 }
 0x11014032 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11014035 => {
  { let v: u16 = 0xffffu16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if (!cpu.cf && !cpu.zf) { pc = 0x1101403f; continue; }
  pc = 0x1101403b; continue;
 }
 0x1101403b => {
  { let v: u16 = cpu.r16(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  pc = 0x1101403f; continue;
 }
 0x1101403f => {
  { cpu.and8(cpu.r8(0xfu32.wrapping_add(cpu.ebp)), 0x80u8); }
  if !cpu.zf { pc = 0x11014057; continue; }
  pc = 0x11014045; continue;
 }
 0x11014045 => {
  { cpu.sub16((cpu.eax as u16), 0x2e42u16); }
  if cpu.cf { cpu.poll(); pc = 0x1101402d; continue; }
  pc = 0x1101404b; continue;
 }
 0x1101404b => {
  { let v: u32 = 0x3u32; cpu.edx = v; }
  { let v: u32 = 0x11027e90u32; cpu.ecx = v; }
  pc = 0x11014067; continue;
 }
 0x11014057 => {
  { cpu.sub16((cpu.eax as u16), 0x232bu16); }
  if cpu.cf { cpu.poll(); pc = 0x1101402d; continue; }
  pc = 0x1101405d; continue;
 }
 0x1101405d => {
  { let v: u32 = 0x4u32; cpu.edx = v; }
  { let v: u32 = 0x11027c9cu32; cpu.ecx = v; }
  pc = 0x11014067; continue;
 }
 0x11014067 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11027ca4u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1101407f); f_110166dc(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.poll(); pc = 0x11014032; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11014084(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11014084); }
 let mut pc: u32 = 0x11014084;
 loop { match pc {
 0x11014084 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.rf80(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u16 = cpu.r16(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u8 = ((cpu.eax >> 8) as u8) & 0x7fu8; cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { cpu.sub16((cpu.eax as u16), 0x400cu16); }
  if cpu.cf { pc = 0x110140ea; continue; }
  pc = 0x11014098; continue;
 }
 0x11014098 => {
  { let v: u16 = 0xffffu16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if (!cpu.cf && !cpu.zf) { pc = 0x110140a2; continue; }
  pc = 0x1101409e; continue;
 }
 0x1101409e => {
  { let v: u16 = cpu.r16(0xeu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  pc = 0x110140a2; continue;
 }
 0x110140a2 => {
  { cpu.and8(cpu.r8(0x11u32.wrapping_add(cpu.ebp)), 0x80u8); }
  if !cpu.zf { pc = 0x110140ba; continue; }
  pc = 0x110140a8; continue;
 }
 0x110140a8 => {
  { cpu.sub16((cpu.eax as u16), 0xb172u16); }
  if cpu.cf { pc = 0x110140ea; continue; }
  pc = 0x110140ae; continue;
 }
 0x110140ae => {
  { let v: u32 = 0x3u32; cpu.edx = v; }
  { let v: u32 = 0x11027e98u32; cpu.ecx = v; }
  pc = 0x110140ca; continue;
 }
 0x110140ba => {
  { cpu.sub16((cpu.eax as u16), 0xb16cu16); }
  if cpu.cf { pc = 0x110140ea; continue; }
  pc = 0x110140c0; continue;
 }
 0x110140c0 => {
  { let v: u32 = 0x4u32; cpu.edx = v; }
  { let v: u32 = 0x11027ca8u32; cpu.ecx = v; }
  pc = 0x110140ca; continue;
 }
 0x110140ca => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.push(v); }
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11027cb2u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110140e5); f_11016624(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  pc = 0x110140ef; continue;
 }
 0x110140ea => {
  cpu.push(0x110140ef); f_110140f4(cpu);
  pc = 0x110140ef; continue;
 }
 0x110140ef => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110140f4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110140f4); }
 let mut pc: u32 = 0x110140f4;
 loop { match pc {
 0x110140f4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v = cpu.rf80(0x11027cb8u32); cpu.fpush(v); }
  { let v = cpu.st(1); cpu.fpush(v); }
  { cpu.fprem(); }
  { let v = cpu.rf80(0x11027cc2u32); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b); cpu.fpop();  }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  {  }
  { let v: u8 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.cf { pc = 0x1101411b; continue; }
  pc = 0x11014117; continue;
 }
 0x11014117 => {
  { let v = cpu.st(0) - cpu.st(1); cpu.set_st(0, v); }
  pc = 0x11014132; continue;
 }
 0x1101411b => {
  { let v = cpu.rf80(0x11027cc2u32); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b); cpu.fpop();  }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  {  }
  { let v: u8 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if (cpu.cf || cpu.zf) { pc = 0x11014132; continue; }
  pc = 0x11014130; continue;
 }
 0x11014130 => {
  { let v = cpu.st(0) + cpu.st(1); cpu.set_st(0, v); }
  pc = 0x11014132; continue;
 }
 0x11014132 => {
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v = cpu.st(0) - cpu.st(2); cpu.set_st(0, v); }
  { let v = cpu.st(0) / cpu.st(1); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.round(cpu.st(0)); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.rf80(0x11027cccu32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(2); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { cpu.fpush(std::f64::consts::LOG2_E); }
  { let v = cpu.st(1) * cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let a = cpu.st(0); cpu.fcom(a, 0.0); }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  {  }
  { let v: u8 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if cpu.cf { pc = 0x1101415f; continue; }
  pc = 0x11014157; continue;
 }
 0x11014157 => {
  { let v = 2f64.powf(cpu.st(0)) - 1.0; cpu.set_st(0, v); }
  { cpu.fpush(1.0); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x11014169; continue;
 }
 0x1101415f => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = 2f64.powf(cpu.st(0)) - 1.0; cpu.set_st(0, v); }
  { cpu.fpush(1.0); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); }
  { let v = cpu.st(0) / cpu.st(1); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x11014169; continue;
 }
 0x11014169 => {
  { cpu.fscale(); }
  { let v = cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11014174(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11014174); }
 let mut pc: u32 = 0x11014174;
 loop { match pc {
 0x11014174 => {
  { cpu.fxam(); }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0x0u32.wrapping_add(cpu.esp), v); }
  {  }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  { let a = (cpu.ecx as u16); let b = (cpu.eax as u16); { let v: u16 = b; cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; } { let v: u16 = a; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; } }
  if cpu.cf { pc = 0x1101418b; continue; }
  pc = 0x11014187; continue;
 }
 0x11014187 => {
  if !cpu.zf { pc = 0x110141a3; continue; }
  pc = 0x11014189; continue;
 }
 0x11014189 => {
  pc = 0x110141cf; continue;
 }
 0x1101418b => {
  if cpu.zf { pc = 0x110141cf; continue; }
  pc = 0x1101418d; continue;
 }
 0x1101418d => {
  if !cpu.pf() { pc = 0x110141cf; continue; }
  pc = 0x1101418f; continue;
 }
 0x1101418f => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf80(0x1102a84au32); cpu.fpush(v); }
  pc = 0x110141c8; continue;
 }
 0x11014199 => {
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b); cpu.fpop(); cpu.fpop();  }
  { let v = cpu.rf80(0x1102a840u32); cpu.fpush(v); }
  pc = 0x110141c8; continue;
 }
 0x110141a3 => {
  { let v = cpu.st(0).abs(); cpu.set_st(0, v); }
  { cpu.fpush(1.0); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b);  }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0x0u32.wrapping_add(cpu.esp), v); }
  {  }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if cpu.zf { cpu.poll(); pc = 0x11014199; continue; }
  pc = 0x110141b5; continue;
 }
 0x110141b5 => {
  if !cpu.cf { pc = 0x110141b9; continue; }
  pc = 0x110141b7; continue;
 }
 0x110141b7 => {
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  pc = 0x110141b9; continue;
 }
 0x110141b9 => {
  { let v = cpu.st(1).atan2(cpu.st(0)); cpu.fpop(); cpu.set_st(0, v); }
  if !cpu.cf { pc = 0x110141c8; continue; }
  pc = 0x110141bd; continue;
 }
 0x110141bd => {
  { let v = cpu.rf80(0x1102a84au32); cpu.fpush(v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v: u8 = ((cpu.ecx >> 8) as u8) ^ 0x2u8; cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x110141c8; continue;
 }
 0x110141c8 => {
  { cpu.and8(((cpu.ecx >> 8) as u8), 0x2u8); }
  if cpu.zf { pc = 0x110141cf; continue; }
  pc = 0x110141cd; continue;
 }
 0x110141cd => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x110141cf; continue;
 }
 0x110141cf => {
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110141e1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110141e1); }
 let mut pc: u32 = 0x110141e1;
 loop { match pc {
 0x110141e1 => {
  { cpu.fpush(std::f64::consts::LOG2_E); }
  { let v: u8 = 0x1u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { cpu.fxam(); }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0x2u32.wrapping_add(cpu.esp), v); }
  if cpu.ecx & 0xffff == 0 { pc = 0x110141f6; continue; }
  pc = 0x110141f4; continue;
 }
 0x110141f4 => {
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  pc = 0x110141f6; continue;
 }
 0x110141f6 => {
  {  }
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  { let a = (cpu.ebx as u16); let b = (cpu.eax as u16); { let v: u16 = b; cpu.ebx = (cpu.ebx & 0xffff0000) | v as u32; } { let v: u16 = a; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; } }
  if cpu.cf { pc = 0x11014210; continue; }
  pc = 0x11014200; continue;
 }
 0x11014200 => {
  if !cpu.zf { pc = 0x11014227; continue; }
  pc = 0x11014202; continue;
 }
 0x11014202 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  if cpu.ecx & 0xffff == 0 { pc = 0x11014209; continue; }
  pc = 0x11014207; continue;
 }
 0x11014207 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x11014209; continue;
 }
 0x11014209 => {
  { cpu.fpush(1.0); }
  pc = 0x1101429d; continue;
 }
 0x11014210 => {
  if cpu.ecx & 0xffff == 0 { pc = 0x11014215; continue; }
  pc = 0x11014213; continue;
 }
 0x11014213 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x11014215; continue;
 }
 0x11014215 => {
  if cpu.zf { pc = 0x11014223; continue; }
  pc = 0x11014217; continue;
 }
 0x11014217 => {
  if !cpu.pf() { pc = 0x11014223; continue; }
  pc = 0x11014219; continue;
 }
 0x11014219 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x1102a862u32); cpu.fpush(v); }
  pc = 0x11014294; continue;
 }
 0x11014223 => {
  { let a = cpu.st(0); cpu.fcom(a, 0.0); }
  pc = 0x1101429d; continue;
 }
 0x11014227 => {
  if cpu.ecx & 0xffff == 0 { pc = 0x1101422c; continue; }
  pc = 0x1101422a; continue;
 }
 0x1101422a => {
  { let v = cpu.st(1) * cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x1101422c; continue;
 }
 0x1101422c => {
  { let v = cpu.st(0).abs(); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf32(0x1102a854u32); cpu.fcom(a, b);  }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0x2u32.wrapping_add(cpu.esp), v); }
  {  }
  { cpu.and8(cpu.r8(0x3u32.wrapping_add(cpu.esp)), 0x41u8); }
  if cpu.zf { pc = 0x11014249; continue; }
  pc = 0x11014241; continue;
 }
 0x11014241 => {
  { let v = 2f64.powf(cpu.st(0)) - 1.0; cpu.set_st(0, v); }
  { cpu.fpush(1.0); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x11014294; continue;
 }
 0x11014249 => {
  { cpu.fpush(1.0); }
  { let v = cpu.st(1); cpu.fpush(v); }
  {  }
  { let v = cpu.fpu_control; cpu.w16(0x2u32.wrapping_add(cpu.esp), v); }
  { cpu.fscale(); }
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esp)) | 0xfu8; cpu.w8(0x3u32.wrapping_add(cpu.esp), v); }
  { cpu.fpu_control = cpu.r16(0x2u32.wrapping_add(cpu.esp)); }
  { let v = cpu.round(cpu.st(0)); cpu.set_st(0, v); }
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esp)) & 0xf3u8; cpu.w8(0x3u32.wrapping_add(cpu.esp), v); }
  { cpu.fpu_control = cpu.r16(0x2u32.wrapping_add(cpu.esp)); }
  { let v = cpu.fi16(cpu.st(0)); cpu.w16(0x0u32.wrapping_add(cpu.esp), v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { cpu.fscale(); }
  { let v = cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = 2f64.powf(cpu.st(0)) - 1.0; cpu.set_st(0, v); }
  { cpu.fpush(1.0); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v: u16 = cpu.shr16(cpu.r16(0x0u32.wrapping_add(cpu.esp)), 1u32); cpu.w16(0x0u32.wrapping_add(cpu.esp), v); }
  if !cpu.cf { pc = 0x1101428b; continue; }
  pc = 0x11014283; continue;
 }
 0x11014283 => {
  { let v = cpu.rf80(0x1102a858u32); cpu.fpush(v); }
  { let v = cpu.st(1) * cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x1101428b; continue;
 }
 0x1101428b => {
  { let v = (cpu.r16(0x0u32.wrapping_add(cpu.esp)) as i16 as f64); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { cpu.fscale(); }
  { let v = cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x11014294; continue;
 }
 0x11014294 => {
  { cpu.and8(((cpu.ebx >> 8) as u8), 0x2u8); }
  if cpu.zf { pc = 0x1101429d; continue; }
  pc = 0x11014299; continue;
 }
 0x11014299 => {
  { cpu.fpush(1.0); }
  { let v = cpu.st(0) / cpu.st(1); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x1101429d; continue;
 }
 0x1101429d => {
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110142a8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110142a8); }
 let mut pc: u32 = 0x110142a8;
 loop { match pc {
 0x110142a8 => {
  { cpu.fpush(std::f64::consts::LOG10_2); }
  pc = 0x110142ae; continue;
 }
 0x110142ae => {
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { cpu.fxam(); }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0xau32.wrapping_add(cpu.esp), v); }
  {  }
  { let v: u8 = cpu.r8(0xbu32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if cpu.cf { pc = 0x110142cd; continue; }
  pc = 0x110142c2; continue;
 }
 0x110142c2 => {
  if cpu.zf { pc = 0x110142c9; continue; }
  pc = 0x110142c4; continue;
 }
 0x110142c4 => {
  { cpu.and8(((cpu.eax >> 8) as u8), 0x2u8); }
  if cpu.zf { pc = 0x110142e6; continue; }
  pc = 0x110142c9; continue;
 }
 0x110142c9 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x110142da; continue;
 }
 0x110142cd => {
  if cpu.zf { pc = 0x110142e2; continue; }
  pc = 0x110142cf; continue;
 }
 0x110142cf => {
  { let v = cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  if !cpu.pf() { pc = 0x110142e2; continue; }
  pc = 0x110142d3; continue;
 }
 0x110142d3 => {
  { let v = cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x2u8); }
  if cpu.zf { pc = 0x110142e8; continue; }
  pc = 0x110142da; continue;
 }
 0x110142da => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x1102a868u32); cpu.fpush(v); }
  pc = 0x110142e2; continue;
 }
 0x110142e2 => {
  { let a = cpu.st(0); cpu.fcom(a, 0.0); }
  pc = 0x110142e8; continue;
 }
 0x110142e6 => {
  { let v = cpu.st(1) * cpu.st(0).log2(); cpu.fpop(); cpu.set_st(0, v); }
  pc = 0x110142e8; continue;
 }
 0x110142e8 => {
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110142ac(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110142ac); }
 let mut pc: u32 = 0x110142ac;
 loop { match pc {
 0x110142ac => {
  { cpu.fpush(std::f64::consts::LN_2); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v: u32 = cpu.esp.wrapping_sub(0xcu32); cpu.esp = v; }
  { cpu.fxam(); }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0xau32.wrapping_add(cpu.esp), v); }
  {  }
  { let v: u8 = cpu.r8(0xbu32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if cpu.cf { pc = 0x110142cd; continue; }
  pc = 0x110142c2; continue;
 }
 0x110142c2 => {
  if cpu.zf { pc = 0x110142c9; continue; }
  pc = 0x110142c4; continue;
 }
 0x110142c4 => {
  { cpu.and8(((cpu.eax >> 8) as u8), 0x2u8); }
  if cpu.zf { pc = 0x110142e6; continue; }
  pc = 0x110142c9; continue;
 }
 0x110142c9 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x110142da; continue;
 }
 0x110142cd => {
  if cpu.zf { pc = 0x110142e2; continue; }
  pc = 0x110142cf; continue;
 }
 0x110142cf => {
  { let v = cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  if !cpu.pf() { pc = 0x110142e2; continue; }
  pc = 0x110142d3; continue;
 }
 0x110142d3 => {
  { let v = cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x2u8); }
  if cpu.zf { pc = 0x110142e8; continue; }
  pc = 0x110142da; continue;
 }
 0x110142da => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x1102a868u32); cpu.fpush(v); }
  pc = 0x110142e2; continue;
 }
 0x110142e2 => {
  { let a = cpu.st(0); cpu.fcom(a, 0.0); }
  pc = 0x110142e8; continue;
 }
 0x110142e6 => {
  { let v = cpu.st(1) * cpu.st(0).log2(); cpu.fpop(); cpu.set_st(0, v); }
  pc = 0x110142e8; continue;
 }
 0x110142e8 => {
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110142ec(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110142ec); }
 let mut pc: u32 = 0x110142ec;
 loop { match pc {
 0x110142ec => {
  { let v: u8 = 0x0u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = 0x110142f6; continue;
 }
 0x110142f6 => {
  { cpu.fxam(); }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0x0u32.wrapping_add(cpu.esp), v); }
  {  }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if cpu.cf { pc = 0x11014314; continue; }
  pc = 0x11014307; continue;
 }
 0x11014307 => {
  if !cpu.zf { pc = 0x11014333; continue; }
  pc = 0x11014309; continue;
 }
 0x11014309 => {
  { cpu.sub8((cpu.ecx as u8), 0x2u8); }
  if !cpu.zf { pc = 0x11014312; continue; }
  pc = 0x1101430e; continue;
 }
 0x1101430e => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { cpu.fpush(1.0); }
  pc = 0x11014312; continue;
 }
 0x11014312 => {
  pc = 0x1101432e; continue;
 }
 0x11014314 => {
  if cpu.zf { pc = 0x11014322; continue; }
  pc = 0x11014316; continue;
 }
 0x11014316 => {
  if !cpu.pf() { pc = 0x11014322; continue; }
  pc = 0x11014318; continue;
 }
 0x11014318 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x1102a894u32); cpu.fpush(v); }
  { let a = cpu.st(0); cpu.fcom(a, 0.0); }
  pc = 0x11014322; continue;
 }
 0x11014322 => {
  pc = 0x1101432e; continue;
 }
 0x11014324 => {
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b); cpu.fpop(); cpu.fpop();  }
  { let v = cpu.rf32(0x1102a894u32); cpu.fpush(v); }
  { let a = cpu.st(0); cpu.fcom(a, 0.0); }
  pc = 0x1101432e; continue;
 }
 0x1101432e => {
  pc = 0x110143ca; continue;
 }
 0x11014333 => {
  { let v = cpu.st(0).abs(); cpu.set_st(0, v); }
  { let v = cpu.rf80(0x1102a880u32); cpu.fpush(v); }
  { cpu.fxam(); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { cpu.fprem(); }
  { let v: u8 = 0x2u8; cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = ((cpu.ecx >> 8) as u8) & ((cpu.eax >> 8) as u8); cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = cpu.shr8(((cpu.ecx >> 8) as u8), 1u32); cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0x0u32.wrapping_add(cpu.esp), v); }
  {  }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if cpu.pf() { cpu.poll(); pc = 0x11014324; continue; }
  pc = 0x11014353; continue;
 }
 0x11014353 => {
  { let v: u8 = 0x3u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8) & ((cpu.eax >> 8) as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.shl8(((cpu.eax >> 8) as u8), 1u32); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = cpu.shl8(((cpu.eax >> 8) as u8), 1u32); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = cpu.rcl8((cpu.eax as u8), 1u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.add8((cpu.eax as u8), 0xfcu8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.rcl8((cpu.eax as u8), 1u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), 0x2u8); }
  if !cpu.zf { pc = 0x1101436a; continue; }
  pc = 0x11014366; continue;
 }
 0x11014366 => {
  { let v: u8 = (cpu.eax as u8).wrapping_add((cpu.ecx as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = 0x0u8; cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x1101436a; continue;
 }
 0x1101436a => {
  { let v: u8 = (cpu.eax as u8) & 0x7u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  if cpu.zf { pc = 0x11014374; continue; }
  pc = 0x11014370; continue;
 }
 0x11014370 => {
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x11014376; continue;
 }
 0x11014374 => {
  { let v = cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x11014376; continue;
 }
 0x11014376 => {
  { cpu.c2 = false; let a = cpu.st(0); cpu.set_st(0, a.tan()); cpu.fpush(1.0); }
  { cpu.sub8((cpu.ecx as u8), 0x4u8); }
  if cpu.zf { pc = 0x1101439d; continue; }
  pc = 0x1101437d; continue;
 }
 0x1101437d => {
  { cpu.and8((cpu.eax as u8), 0x3u8); }
  if cpu.pf() { pc = 0x11014383; continue; }
  pc = 0x11014381; continue;
 }
 0x11014381 => {
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  pc = 0x11014383; continue;
 }
 0x11014383 => {
  { let v = cpu.st(1); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(0); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0) * cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0).sqrt(); cpu.set_st(0, v); }
  { let v: u8 = cpu.shr8((cpu.eax as u8), 1u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.shr8((cpu.eax as u8), 1u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.xor8((cpu.eax as u8), ((cpu.ecx >> 8) as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x11014399; continue; }
  pc = 0x11014397; continue;
 }
 0x11014397 => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x11014399; continue;
 }
 0x11014399 => {
  { let v = cpu.st(1) / cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x110143ca; continue;
 }
 0x1101439d => {
  { let v: u8 = (cpu.eax as u8); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = cpu.shr8(((cpu.eax >> 8) as u8), 1u32); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = ((cpu.eax >> 8) as u8) & 0x1u8; cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = cpu.xor8(((cpu.eax >> 8) as u8), ((cpu.ecx >> 8) as u8)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  if cpu.zf { pc = 0x110143aa; continue; }
  pc = 0x110143a8; continue;
 }
 0x110143a8 => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x110143aa; continue;
 }
 0x110143aa => {
  { cpu.and8((cpu.eax as u8), 0x3u8); }
  if cpu.pf() { pc = 0x110143c8; continue; }
  pc = 0x110143ae; continue;
 }
 0x110143ae => {
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let a = cpu.st(0); cpu.fcom(a, 0.0); }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0x0u32.wrapping_add(cpu.esp), v); }
  {  }
  { cpu.and8(cpu.r8(0x1u32.wrapping_add(cpu.esp)), 0x40u8); }
  if cpu.zf { pc = 0x110143c8; continue; }
  pc = 0x110143be; continue;
 }
 0x110143be => {
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b); cpu.fpop(); cpu.fpop();  }
  { let v = cpu.rf32(0x1102a898u32); cpu.fpush(v); }
  pc = 0x110143ca; continue;
 }
 0x110143c8 => {
  { let v = cpu.st(1) / cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x110143ca; continue;
 }
 0x110143ca => {
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110142f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110142f0); }
 let mut pc: u32 = 0x110142f0;
 loop { match pc {
 0x110142f0 => {
  { let v: u8 = 0x2u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = 0x110142f6; continue;
 }
 0x110142f6 => {
  { cpu.fxam(); }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0x0u32.wrapping_add(cpu.esp), v); }
  {  }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if cpu.cf { pc = 0x11014314; continue; }
  pc = 0x11014307; continue;
 }
 0x11014307 => {
  if !cpu.zf { pc = 0x11014333; continue; }
  pc = 0x11014309; continue;
 }
 0x11014309 => {
  { cpu.sub8((cpu.ecx as u8), 0x2u8); }
  if !cpu.zf { pc = 0x11014312; continue; }
  pc = 0x1101430e; continue;
 }
 0x1101430e => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { cpu.fpush(1.0); }
  pc = 0x11014312; continue;
 }
 0x11014312 => {
  pc = 0x1101432e; continue;
 }
 0x11014314 => {
  if cpu.zf { pc = 0x11014322; continue; }
  pc = 0x11014316; continue;
 }
 0x11014316 => {
  if !cpu.pf() { pc = 0x11014322; continue; }
  pc = 0x11014318; continue;
 }
 0x11014318 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x1102a894u32); cpu.fpush(v); }
  { let a = cpu.st(0); cpu.fcom(a, 0.0); }
  pc = 0x11014322; continue;
 }
 0x11014322 => {
  pc = 0x1101432e; continue;
 }
 0x11014324 => {
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b); cpu.fpop(); cpu.fpop();  }
  { let v = cpu.rf32(0x1102a894u32); cpu.fpush(v); }
  { let a = cpu.st(0); cpu.fcom(a, 0.0); }
  pc = 0x1101432e; continue;
 }
 0x1101432e => {
  pc = 0x110143ca; continue;
 }
 0x11014333 => {
  { let v = cpu.st(0).abs(); cpu.set_st(0, v); }
  { let v = cpu.rf80(0x1102a880u32); cpu.fpush(v); }
  { cpu.fxam(); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { cpu.fprem(); }
  { let v: u8 = 0x2u8; cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = ((cpu.ecx >> 8) as u8) & ((cpu.eax >> 8) as u8); cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = cpu.shr8(((cpu.ecx >> 8) as u8), 1u32); cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0x0u32.wrapping_add(cpu.esp), v); }
  {  }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if cpu.pf() { cpu.poll(); pc = 0x11014324; continue; }
  pc = 0x11014353; continue;
 }
 0x11014353 => {
  { let v: u8 = 0x3u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8) & ((cpu.eax >> 8) as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.shl8(((cpu.eax >> 8) as u8), 1u32); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = cpu.shl8(((cpu.eax >> 8) as u8), 1u32); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = cpu.rcl8((cpu.eax as u8), 1u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.add8((cpu.eax as u8), 0xfcu8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.rcl8((cpu.eax as u8), 1u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), 0x2u8); }
  if !cpu.zf { pc = 0x1101436a; continue; }
  pc = 0x11014366; continue;
 }
 0x11014366 => {
  { let v: u8 = (cpu.eax as u8).wrapping_add((cpu.ecx as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = 0x0u8; cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x1101436a; continue;
 }
 0x1101436a => {
  { let v: u8 = (cpu.eax as u8) & 0x7u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  if cpu.zf { pc = 0x11014374; continue; }
  pc = 0x11014370; continue;
 }
 0x11014370 => {
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x11014376; continue;
 }
 0x11014374 => {
  { let v = cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x11014376; continue;
 }
 0x11014376 => {
  { cpu.c2 = false; let a = cpu.st(0); cpu.set_st(0, a.tan()); cpu.fpush(1.0); }
  { cpu.sub8((cpu.ecx as u8), 0x4u8); }
  if cpu.zf { pc = 0x1101439d; continue; }
  pc = 0x1101437d; continue;
 }
 0x1101437d => {
  { cpu.and8((cpu.eax as u8), 0x3u8); }
  if cpu.pf() { pc = 0x11014383; continue; }
  pc = 0x11014381; continue;
 }
 0x11014381 => {
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  pc = 0x11014383; continue;
 }
 0x11014383 => {
  { let v = cpu.st(1); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(0); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0) * cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0).sqrt(); cpu.set_st(0, v); }
  { let v: u8 = cpu.shr8((cpu.eax as u8), 1u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.shr8((cpu.eax as u8), 1u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.xor8((cpu.eax as u8), ((cpu.ecx >> 8) as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x11014399; continue; }
  pc = 0x11014397; continue;
 }
 0x11014397 => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x11014399; continue;
 }
 0x11014399 => {
  { let v = cpu.st(1) / cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x110143ca; continue;
 }
 0x1101439d => {
  { let v: u8 = (cpu.eax as u8); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = cpu.shr8(((cpu.eax >> 8) as u8), 1u32); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = ((cpu.eax >> 8) as u8) & 0x1u8; cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = cpu.xor8(((cpu.eax >> 8) as u8), ((cpu.ecx >> 8) as u8)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  if cpu.zf { pc = 0x110143aa; continue; }
  pc = 0x110143a8; continue;
 }
 0x110143a8 => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x110143aa; continue;
 }
 0x110143aa => {
  { cpu.and8((cpu.eax as u8), 0x3u8); }
  if cpu.pf() { pc = 0x110143c8; continue; }
  pc = 0x110143ae; continue;
 }
 0x110143ae => {
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let a = cpu.st(0); cpu.fcom(a, 0.0); }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0x0u32.wrapping_add(cpu.esp), v); }
  {  }
  { cpu.and8(cpu.r8(0x1u32.wrapping_add(cpu.esp)), 0x40u8); }
  if cpu.zf { pc = 0x110143c8; continue; }
  pc = 0x110143be; continue;
 }
 0x110143be => {
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b); cpu.fpop(); cpu.fpop();  }
  { let v = cpu.rf32(0x1102a898u32); cpu.fpush(v); }
  pc = 0x110143ca; continue;
 }
 0x110143c8 => {
  { let v = cpu.st(1) / cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x110143ca; continue;
 }
 0x110143ca => {
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110142f4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110142f4); }
 let mut pc: u32 = 0x110142f4;
 loop { match pc {
 0x110142f4 => {
  { let v: u8 = 0x4u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.fxam(); }
  { let v: u32 = cpu.esp.wrapping_sub(0x4u32); cpu.esp = v; }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0x0u32.wrapping_add(cpu.esp), v); }
  {  }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if cpu.cf { pc = 0x11014314; continue; }
  pc = 0x11014307; continue;
 }
 0x11014307 => {
  if !cpu.zf { pc = 0x11014333; continue; }
  pc = 0x11014309; continue;
 }
 0x11014309 => {
  { cpu.sub8((cpu.ecx as u8), 0x2u8); }
  if !cpu.zf { pc = 0x11014312; continue; }
  pc = 0x1101430e; continue;
 }
 0x1101430e => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { cpu.fpush(1.0); }
  pc = 0x11014312; continue;
 }
 0x11014312 => {
  pc = 0x1101432e; continue;
 }
 0x11014314 => {
  if cpu.zf { pc = 0x11014322; continue; }
  pc = 0x11014316; continue;
 }
 0x11014316 => {
  if !cpu.pf() { pc = 0x11014322; continue; }
  pc = 0x11014318; continue;
 }
 0x11014318 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf32(0x1102a894u32); cpu.fpush(v); }
  { let a = cpu.st(0); cpu.fcom(a, 0.0); }
  pc = 0x11014322; continue;
 }
 0x11014322 => {
  pc = 0x1101432e; continue;
 }
 0x11014324 => {
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b); cpu.fpop(); cpu.fpop();  }
  { let v = cpu.rf32(0x1102a894u32); cpu.fpush(v); }
  { let a = cpu.st(0); cpu.fcom(a, 0.0); }
  pc = 0x1101432e; continue;
 }
 0x1101432e => {
  pc = 0x110143ca; continue;
 }
 0x11014333 => {
  { let v = cpu.st(0).abs(); cpu.set_st(0, v); }
  { let v = cpu.rf80(0x1102a880u32); cpu.fpush(v); }
  { cpu.fxam(); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { cpu.fprem(); }
  { let v: u8 = 0x2u8; cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = ((cpu.ecx >> 8) as u8) & ((cpu.eax >> 8) as u8); cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = cpu.shr8(((cpu.ecx >> 8) as u8), 1u32); cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0x0u32.wrapping_add(cpu.esp), v); }
  {  }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if cpu.pf() { cpu.poll(); pc = 0x11014324; continue; }
  pc = 0x11014353; continue;
 }
 0x11014353 => {
  { let v: u8 = 0x3u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8) & ((cpu.eax >> 8) as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.shl8(((cpu.eax >> 8) as u8), 1u32); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = cpu.shl8(((cpu.eax >> 8) as u8), 1u32); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = cpu.rcl8((cpu.eax as u8), 1u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.add8((cpu.eax as u8), 0xfcu8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.rcl8((cpu.eax as u8), 1u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), 0x2u8); }
  if !cpu.zf { pc = 0x1101436a; continue; }
  pc = 0x11014366; continue;
 }
 0x11014366 => {
  { let v: u8 = (cpu.eax as u8).wrapping_add((cpu.ecx as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = 0x0u8; cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x1101436a; continue;
 }
 0x1101436a => {
  { let v: u8 = (cpu.eax as u8) & 0x7u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  if cpu.zf { pc = 0x11014374; continue; }
  pc = 0x11014370; continue;
 }
 0x11014370 => {
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x11014376; continue;
 }
 0x11014374 => {
  { let v = cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x11014376; continue;
 }
 0x11014376 => {
  { cpu.c2 = false; let a = cpu.st(0); cpu.set_st(0, a.tan()); cpu.fpush(1.0); }
  { cpu.sub8((cpu.ecx as u8), 0x4u8); }
  if cpu.zf { pc = 0x1101439d; continue; }
  pc = 0x1101437d; continue;
 }
 0x1101437d => {
  { cpu.and8((cpu.eax as u8), 0x3u8); }
  if cpu.pf() { pc = 0x11014383; continue; }
  pc = 0x11014381; continue;
 }
 0x11014381 => {
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  pc = 0x11014383; continue;
 }
 0x11014383 => {
  { let v = cpu.st(1); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.st(0); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0) * cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0).sqrt(); cpu.set_st(0, v); }
  { let v: u8 = cpu.shr8((cpu.eax as u8), 1u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.shr8((cpu.eax as u8), 1u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.xor8((cpu.eax as u8), ((cpu.ecx >> 8) as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x11014399; continue; }
  pc = 0x11014397; continue;
 }
 0x11014397 => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x11014399; continue;
 }
 0x11014399 => {
  { let v = cpu.st(1) / cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x110143ca; continue;
 }
 0x1101439d => {
  { let v: u8 = (cpu.eax as u8); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = cpu.shr8(((cpu.eax >> 8) as u8), 1u32); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = ((cpu.eax >> 8) as u8) & 0x1u8; cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = cpu.xor8(((cpu.eax >> 8) as u8), ((cpu.ecx >> 8) as u8)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  if cpu.zf { pc = 0x110143aa; continue; }
  pc = 0x110143a8; continue;
 }
 0x110143a8 => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x110143aa; continue;
 }
 0x110143aa => {
  { cpu.and8((cpu.eax as u8), 0x3u8); }
  if cpu.pf() { pc = 0x110143c8; continue; }
  pc = 0x110143ae; continue;
 }
 0x110143ae => {
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let a = cpu.st(0); cpu.fcom(a, 0.0); }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0x0u32.wrapping_add(cpu.esp), v); }
  {  }
  { cpu.and8(cpu.r8(0x1u32.wrapping_add(cpu.esp)), 0x40u8); }
  if cpu.zf { pc = 0x110143c8; continue; }
  pc = 0x110143be; continue;
 }
 0x110143be => {
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b); cpu.fpop(); cpu.fpop();  }
  { let v = cpu.rf32(0x1102a898u32); cpu.fpush(v); }
  pc = 0x110143ca; continue;
 }
 0x110143c8 => {
  { let v = cpu.st(1) / cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x110143ca; continue;
 }
 0x110143ca => {
  { let v: u32 = cpu.add32(cpu.esp, 0x4u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110143d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110143d0); }
 let mut pc: u32 = 0x110143d0;
 loop { match pc {
 0x110143d0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  {  }
  { let v: u8 = cpu.and8(cpu.r8(0xfu32.wrapping_add(cpu.ebp)), 0x7fu8); cpu.w8(0xfu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110143e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110143e0); }
 let mut pc: u32 = 0x110143e0;
 loop { match pc {
 0x110143e0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.rf80(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0).abs(); cpu.set_st(0, v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110143f8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110143f8); }
 let mut pc: u32 = 0x110143f8;
 loop { match pc {
 0x110143f8 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = (cpu.r64(0x0u32.wrapping_add(cpu.eax)) as i64 as f64); cpu.fpush(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11014400(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11014400); }
 let mut pc: u32 = 0x11014400;
 loop { match pc {
 0x11014400 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.rf80(0x0u32.wrapping_add(cpu.edx)); cpu.fpush(v); }
  { let v = cpu.fi64(cpu.st(0)); cpu.w64(0x0u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11014410(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11014410); }
 let mut pc: u32 = 0x11014410;
 loop { match pc {
 0x11014410 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u16 = cpu.r16(0xeu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.shl16((cpu.eax as u16), 1u32); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), 0x8680u16); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1101442a; continue; }
  pc = 0x11014423; continue;
 }
 0x11014423 => {
  { let v: u8 = 0x4u8; cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  cpu.push(0x1101442a); f_11014efc(cpu);
  pc = 0x1101442a; continue;
 }
 0x1101442a => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1101442c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1101442c); }
 let mut pc: u32 = 0x1101442c;
 loop { match pc {
 0x1101442c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.rf80(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u16 = cpu.r16(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16) & 0x7fffu16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), 0x403fu16); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11014447; continue; }
  pc = 0x11014440; continue;
 }
 0x11014440 => {
  { let v: u8 = 0x4u8; cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  cpu.push(0x11014447); f_11014efc(cpu);
  pc = 0x11014447; continue;
 }
 0x11014447 => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1101444c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1101444c); }
 let mut pc: u32 = 0x1101444c;
 loop { match pc {
 0x1101444c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v = cpu.rf64(0x10u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u16 = cpu.r16(0x16u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.shl16((cpu.eax as u16), 1u32); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if cpu.zf { pc = 0x11014493; continue; }
  pc = 0x1101445e; continue;
 }
 0x1101445e => {
  { cpu.sub16((cpu.eax as u16), 0xffe0u16); }
  if !cpu.cf { pc = 0x1101448a; continue; }
  pc = 0x11014464; continue;
 }
 0x11014464 => {
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u16 = cpu.r16(0xeu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.shl16((cpu.eax as u16), 1u32); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if cpu.zf { pc = 0x11014491; continue; }
  pc = 0x11014470; continue;
 }
 0x11014470 => {
  { cpu.sub16((cpu.eax as u16), 0xffe0u16); }
  if !cpu.cf { pc = 0x11014491; continue; }
  pc = 0x11014476; continue;
 }
 0x11014476 => {
  { cpu.fprem(); }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  {  }
  { let v: u16 = cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if cpu.pf() { cpu.poll(); pc = 0x11014476; continue; }
  pc = 0x11014484; continue;
 }
 0x11014484 => {
  { let v = cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x11014486; continue;
 }
 0x11014486 => {
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1101448a => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  cpu.poll(); pc = 0x11014486; continue;
 }
 0x11014491 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x11014493; continue;
 }
 0x11014493 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { cpu.fpush(0.0); }
  cpu.poll(); pc = 0x11014486; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1101449c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1101449c); }
 let mut pc: u32 = 0x1101449c;
 loop { match pc {
 0x1101449c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v = cpu.rf80(0x14u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u16 = cpu.r16(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.shl16((cpu.eax as u16), 1u32); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if cpu.zf { pc = 0x110144e3; continue; }
  pc = 0x110144ae; continue;
 }
 0x110144ae => {
  { cpu.sub16((cpu.eax as u16), 0xfffeu16); }
  if !cpu.cf { pc = 0x110144da; continue; }
  pc = 0x110144b4; continue;
 }
 0x110144b4 => {
  { let v = cpu.rf80(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u16 = cpu.r16(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.shl16((cpu.eax as u16), 1u32); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if cpu.zf { pc = 0x110144e1; continue; }
  pc = 0x110144c0; continue;
 }
 0x110144c0 => {
  { cpu.sub16((cpu.eax as u16), 0xfffeu16); }
  if !cpu.cf { pc = 0x110144e1; continue; }
  pc = 0x110144c6; continue;
 }
 0x110144c6 => {
  { cpu.fprem(); }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  {  }
  { let v: u16 = cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if cpu.pf() { cpu.poll(); pc = 0x110144c6; continue; }
  pc = 0x110144d4; continue;
 }
 0x110144d4 => {
  { let v = cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x110144d6; continue;
 }
 0x110144d6 => {
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110144da => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf80(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  cpu.poll(); pc = 0x110144d6; continue;
 }
 0x110144e1 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x110144e3; continue;
 }
 0x110144e3 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { cpu.fpush(0.0); }
  cpu.poll(); pc = 0x110144d6; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110144ec(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110144ec); }
 let mut pc: u32 = 0x110144ec;
 loop { match pc {
 0x110144ec => {
  {  }
  { cpu.top = 0; cpu.fpu_control = 0x37f; }
  { let v = 0x1fffu32; cpu.push(v); }
  { let v = cpu.r32(0x11027e88u32); cpu.push(v); }
  cpu.push(0x110144ff); f_11013fc0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11014504(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11014504); }
 let mut pc: u32 = 0x11014504;
 loop { match pc {
 0x11014504 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let a = cpu.st(0); cpu.fcom(a, 0.0); }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  {  }
  { let v: u8 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if cpu.zf { pc = 0x11014535; continue; }
  pc = 0x11014523; continue;
 }
 0x11014523 => {
  cpu.unimplemented(0x11014523, "Fxtract");
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.fi32(cpu.st(0)); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); cpu.fpop(); }
  { cpu.fpush(1.0); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { cpu.fscale(); }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v = cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x11014535; continue;
 }
 0x11014535 => {
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1101453c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1101453c); }
 let mut pc: u32 = 0x1101453c;
 loop { match pc {
 0x1101453c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v = cpu.rf80(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let a = cpu.st(0); cpu.fcom(a, 0.0); }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  {  }
  { let v: u8 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if cpu.zf { pc = 0x1101456d; continue; }
  pc = 0x1101455b; continue;
 }
 0x1101455b => {
  cpu.unimplemented(0x1101455b, "Fxtract");
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.fi32(cpu.st(0)); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); cpu.fpop(); }
  { cpu.fpush(1.0); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { cpu.fscale(); }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ecx))); cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v = cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x1101456d; continue;
 }
 0x1101456d => {
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11014574(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11014574); }
 let mut pc: u32 = 0x11014574;
 loop { match pc {
 0x11014574 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.esp = v; }
  {  }
  { let v = cpu.fpu_control; cpu.w16(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  {  }
  { let v: u8 = cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.or8(cpu.r8(0xfffffffdu32.wrapping_add(cpu.ebp)), 0xcu8); cpu.w8(0xfffffffdu32.wrapping_add(cpu.ebp), v); }
  { cpu.fpu_control = cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)); }
  { let v = cpu.fi64(cpu.st(0)); cpu.w64(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xfffffffdu32.wrapping_add(cpu.ebp), v); }
  { cpu.fpu_control = cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1101459c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1101459c); }
 let mut pc: u32 = 0x1101459c;
 loop { match pc {
 0x1101459c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0xfffffff6u32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x7u32.wrapping_add(cpu.eax)), 0x80u8); }
  if !cpu.zf { pc = 0x110145b1; continue; }
  pc = 0x110145ab; continue;
 }
 0x110145ab => {
  { let v = (cpu.r64(0x0u32.wrapping_add(cpu.eax)) as i64 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110145b1 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff6u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffau32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = 0x403eu16; cpu.w16(0xfffffffeu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.rf80(0xfffffff6u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110145cc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110145cc); }
 let mut pc: u32 = 0x110145cc;
 loop { match pc {
 0x110145cc => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { cpu.sub16(cpu.r16(0x8u32.wrapping_add(cpu.edx)), 0x403eu16); }
  if cpu.zf { pc = 0x110145e2; continue; }
  pc = 0x110145dc; continue;
 }
 0x110145dc => {
  { let v = cpu.rf80(0x0u32.wrapping_add(cpu.edx)); cpu.fpush(v); }
  { let v = cpu.fi64(cpu.st(0)); cpu.w64(0x0u32.wrapping_add(cpu.eax), v); cpu.fpop(); }
  {  }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110145e2 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110145f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110145f0); }
 let mut pc: u32 = 0x110145f0;
 loop { match pc {
 0x110145f0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.rf80(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { cpu.fxam(); }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  {  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  {  }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11014604(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11014604); }
 let mut pc: u32 = 0x11014604;
 loop { match pc {
 0x11014604 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u16 = cpu.r16(0xeu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v = cpu.st(0) * cpu.st(0); cpu.set_st(0, v); }
  { let v: u16 = cpu.shl16((cpu.eax as u16), 1u32); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), 0xffe0u16); }
  if !cpu.cf { pc = 0x1101464a; continue; }
  pc = 0x1101461c; continue;
 }
 0x1101461c => {
  { let v = cpu.rf64(0x10u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u16 = cpu.r16(0x16u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v = cpu.st(0) * cpu.st(0); cpu.set_st(0, v); }
  { let v: u16 = cpu.shl16((cpu.eax as u16), 1u32); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), 0xffe0u16); }
  if !cpu.cf { pc = 0x11014648; continue; }
  pc = 0x1101462e; continue;
 }
 0x1101462e => {
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0).sqrt(); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.rf64(0x11027e90u32); cpu.fcom(a, b);  }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and16(cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x4500u16); }
  if cpu.zf { pc = 0x1101464a; continue; }
  pc = 0x11014644; continue;
 }
 0x11014644 => {
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11014648 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x1101464a; continue;
 }
 0x1101464a => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.r32(0x11027e94u32); cpu.push(v); }
  { let v = cpu.r32(0x11027e90u32); cpu.push(v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11027cdcu32; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  cpu.push(0x1101466c); f_110166dc(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.poll(); pc = 0x11014644; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11014674(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11014674); }
 let mut pc: u32 = 0x11014674;
 loop { match pc {
 0x11014674 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.rf80(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u16 = cpu.r16(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16) & 0x7fffu16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), 0x5ffeu16); }
  if !cpu.cf { pc = 0x110146a5; continue; }
  pc = 0x11014688; continue;
 }
 0x11014688 => {
  { let v = cpu.st(0) * cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.rf80(0x14u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u16 = cpu.r16(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16) & 0x7fffu16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), 0x5ffeu16); }
  if !cpu.cf { pc = 0x110146a3; continue; }
  pc = 0x1101469b; continue;
 }
 0x1101469b => {
  { let v = cpu.st(0) * cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0).sqrt(); cpu.set_st(0, v); }
  pc = 0x110146a1; continue;
 }
 0x110146a1 => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110146a3 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x110146a5; continue;
 }
 0x110146a5 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.r32(0x11027ea0u32); cpu.push(v); }
  { let v = cpu.r32(0x11027e9cu32); cpu.push(v); }
  { let v = cpu.r32(0x11027e98u32); cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11027ce4u32; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  cpu.push(0x110146cd); f_11016624(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  cpu.poll(); pc = 0x110146a1; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110146d4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110146d4); }
 let mut pc: u32 = 0x110146d4;
 loop { match pc {
 0x110146d4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = (cpu.r16(0x10u32.wrapping_add(cpu.ebp)) as i16 as f64); cpu.fpush(v); }
  { let v: u16 = 0x7ff0u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.and16((cpu.eax as u16), cpu.r16(0xeu32.wrapping_add(cpu.ebp))); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u8 = 0x4u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u16 = cpu.ror16((cpu.eax as u16), (cpu.ecx & 0xff)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  if cpu.zf { pc = 0x1101470b; continue; }
  pc = 0x110146f0; continue;
 }
 0x110146f0 => {
  { let v: u16 = cpu.r16(0x10u32.wrapping_add(cpu.ebp)); cpu.ebx = (cpu.ebx & 0xffff0000) | v as u32; }
  { cpu.sub8(((cpu.ebx >> 8) as u8), 0x7u8); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11014712; continue; }
  pc = 0x110146f9; continue;
 }
 0x110146f9 => {
  { cpu.sub8(((cpu.ebx >> 8) as u8), 0xf9u8); }
  if (cpu.sf != cpu.of) { pc = 0x11014712; continue; }
  pc = 0x110146fe; continue;
 }
 0x110146fe => {
  { let v: u16 = cpu.add16((cpu.eax as u16), (cpu.ebx as u16)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1101471e; continue; }
  pc = 0x11014703; continue;
 }
 0x11014703 => {
  { cpu.sub16((cpu.eax as u16), 0x7ffu16); }
  if (cpu.sf == cpu.of) { pc = 0x11014712; continue; }
  pc = 0x11014709; continue;
 }
 0x11014709 => {
  { cpu.fscale(); }
  pc = 0x1101470b; continue;
 }
 0x1101470b => {
  { let v = cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x1101470d; continue;
 }
 0x1101470d => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11014712 => {
  { let v: u32 = 0x3u32; cpu.edx = v; }
  { let v: u32 = 0x11027e90u32; cpu.ecx = v; }
  pc = 0x11014728; continue;
 }
 0x1101471e => {
  { let v: u32 = 0x4u32; cpu.edx = v; }
  { let v: u32 = 0x11027cecu32; cpu.ecx = v; }
  pc = 0x11014728; continue;
 }
 0x11014728 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.push(v); }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11027cf4u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11014745); f_110166dc(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.poll(); pc = 0x1101470d; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1101474c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1101474c); }
 let mut pc: u32 = 0x1101474c;
 loop { match pc {
 0x1101474c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0xfffffff6u32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v = (cpu.r16(0x14u32.wrapping_add(cpu.ebp)) as i16 as f64); cpu.fpush(v); }
  { let v: u16 = 0x7fffu16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.and16((cpu.eax as u16), cpu.r16(0x10u32.wrapping_add(cpu.ebp))); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v = cpu.rf80(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  if cpu.zf { pc = 0x11014772; continue; }
  pc = 0x11014762; continue;
 }
 0x11014762 => {
  { let v: u16 = cpu.add16((cpu.eax as u16), cpu.r16(0x14u32.wrapping_add(cpu.ebp))); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if cpu.of { pc = 0x11014778; continue; }
  pc = 0x11014768; continue;
 }
 0x11014768 => {
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11014784; continue; }
  pc = 0x1101476a; continue;
 }
 0x1101476a => {
  { cpu.sub16((cpu.eax as u16), 0x7fffu16); }
  if cpu.zf { pc = 0x11014778; continue; }
  pc = 0x11014770; continue;
 }
 0x11014770 => {
  { cpu.fscale(); }
  pc = 0x11014772; continue;
 }
 0x11014772 => {
  { let v = cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x11014774; continue;
 }
 0x11014774 => {
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11014778 => {
  { let v: u32 = 0x3u32; cpu.edx = v; }
  { let v: u32 = 0x11027e98u32; cpu.ecx = v; }
  pc = 0x1101478e; continue;
 }
 0x11014784 => {
  { let v: u32 = 0x4u32; cpu.edx = v; }
  { let v: u32 = 0x11027cfcu32; cpu.ecx = v; }
  pc = 0x1101478e; continue;
 }
 0x1101478e => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0xfffffff6u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.push(v); }
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.push(v); }
  { let v: u32 = 0xfffffff6u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11027d06u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110147ae); f_11016624(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  cpu.poll(); pc = 0x11014774; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110147b4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110147b4); }
 let mut pc: u32 = 0x110147b4;
 loop { match pc {
 0x110147b4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u16 = cpu.r16(0xeu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.shl16((cpu.eax as u16), 1u32); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if cpu.zf { pc = 0x110147d9; continue; }
  pc = 0x110147c7; continue;
 }
 0x110147c7 => {
  if cpu.cf { pc = 0x110147fa; continue; }
  pc = 0x110147c9; continue;
 }
 0x110147c9 => {
  { cpu.sub16((cpu.eax as u16), 0xffe0u16); }
  if cpu.zf { pc = 0x110147ee; continue; }
  pc = 0x110147cf; continue;
 }
 0x110147cf => {
  cpu.push(0x110147d4); f_110142ac(cpu);
  pc = 0x110147d4; continue;
 }
 0x110147d4 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110147d9 => {
  { let v: u32 = 0x2u32; cpu.edx = v; }
  { let v = cpu.rf64(0x11027e90u32); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x11014804; continue;
 }
 0x110147ee => {
  { let v: u32 = 0x3u32; cpu.edx = v; }
  { let v: u32 = 0x11027e90u32; cpu.ecx = v; }
  pc = 0x11014804; continue;
 }
 0x110147fa => {
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = 0x11027d10u32; cpu.ecx = v; }
  pc = 0x11014804; continue;
 }
 0x11014804 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11027d18u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1101481c); f_110166dc(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.poll(); pc = 0x110147d4; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11014824(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11014824); }
 let mut pc: u32 = 0x11014824;
 loop { match pc {
 0x11014824 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u16 = cpu.r16(0xeu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.shl16((cpu.eax as u16), 1u32); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if cpu.zf { pc = 0x11014849; continue; }
  pc = 0x11014837; continue;
 }
 0x11014837 => {
  if cpu.cf { pc = 0x1101486a; continue; }
  pc = 0x11014839; continue;
 }
 0x11014839 => {
  { cpu.sub16((cpu.eax as u16), 0xffe0u16); }
  if cpu.zf { pc = 0x1101485e; continue; }
  pc = 0x1101483f; continue;
 }
 0x1101483f => {
  cpu.push(0x11014844); f_110142a8(cpu);
  pc = 0x11014844; continue;
 }
 0x11014844 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11014849 => {
  { let v: u32 = 0x2u32; cpu.edx = v; }
  { let v = cpu.rf64(0x11027e90u32); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x11014874; continue;
 }
 0x1101485e => {
  { let v: u32 = 0x3u32; cpu.edx = v; }
  { let v: u32 = 0x11027e90u32; cpu.ecx = v; }
  pc = 0x11014874; continue;
 }
 0x1101486a => {
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = 0x11027d1cu32; cpu.ecx = v; }
  pc = 0x11014874; continue;
 }
 0x11014874 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11027d24u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1101488c); f_110166dc(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.poll(); pc = 0x11014844; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11014894(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11014894); }
 let mut pc: u32 = 0x11014894;
 loop { match pc {
 0x11014894 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0xfffffff6u32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.rf80(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u16 = cpu.r16(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.shl16((cpu.eax as u16), 1u32); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if cpu.zf { pc = 0x110148b9; continue; }
  pc = 0x110148a7; continue;
 }
 0x110148a7 => {
  if cpu.cf { pc = 0x110148da; continue; }
  pc = 0x110148a9; continue;
 }
 0x110148a9 => {
  { cpu.sub16((cpu.eax as u16), 0xfffeu16); }
  if cpu.zf { pc = 0x110148ce; continue; }
  pc = 0x110148af; continue;
 }
 0x110148af => {
  cpu.push(0x110148b4); f_110142a8(cpu);
  pc = 0x110148b4; continue;
 }
 0x110148b4 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110148b9 => {
  { let v: u32 = 0x2u32; cpu.edx = v; }
  { let v = cpu.rf80(0x11027e98u32); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf80(0xfffffff6u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = 0xfffffff6u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x110148e4; continue;
 }
 0x110148ce => {
  { let v: u32 = 0x3u32; cpu.edx = v; }
  { let v: u32 = 0x11027e98u32; cpu.ecx = v; }
  pc = 0x110148e4; continue;
 }
 0x110148da => {
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = 0x11027d2cu32; cpu.ecx = v; }
  pc = 0x110148e4; continue;
 }
 0x110148e4 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.push(v); }
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11027d36u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110148ff); f_11016624(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  cpu.poll(); pc = 0x110148b4; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11014904(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11014904); }
 let mut pc: u32 = 0x11014904;
 loop { match pc {
 0x11014904 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0xfffffff6u32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.rf80(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u16 = cpu.r16(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.shl16((cpu.eax as u16), 1u32); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if cpu.zf { pc = 0x11014929; continue; }
  pc = 0x11014917; continue;
 }
 0x11014917 => {
  if cpu.cf { pc = 0x1101494a; continue; }
  pc = 0x11014919; continue;
 }
 0x11014919 => {
  { cpu.sub16((cpu.eax as u16), 0xfffeu16); }
  if cpu.zf { pc = 0x1101493e; continue; }
  pc = 0x1101491f; continue;
 }
 0x1101491f => {
  cpu.push(0x11014924); f_110142ac(cpu);
  pc = 0x11014924; continue;
 }
 0x11014924 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11014929 => {
  { let v: u32 = 0x2u32; cpu.edx = v; }
  { let v = cpu.rf80(0x11027e98u32); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf80(0xfffffff6u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = 0xfffffff6u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x11014954; continue;
 }
 0x1101493e => {
  { let v: u32 = 0x3u32; cpu.edx = v; }
  { let v: u32 = 0x11027e98u32; cpu.ecx = v; }
  pc = 0x11014954; continue;
 }
 0x1101494a => {
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = 0x11027d40u32; cpu.ecx = v; }
  pc = 0x11014954; continue;
 }
 0x11014954 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.push(v); }
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11027d4au32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1101496f); f_11016624(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  cpu.poll(); pc = 0x11014924; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11014974(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11014974); }
 let mut pc: u32 = 0x11014974;
 loop { match pc {
 0x11014974 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.rol32(cpu.eax, (cpu.ecx & 0xff)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11014980(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11014980); }
 let mut pc: u32 = 0x11014980;
 loop { match pc {
 0x11014980 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.ror32(cpu.eax, (cpu.ecx & 0xff)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1101498c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1101498c); }
 let mut pc: u32 = 0x1101498c;
 loop { match pc {
 0x1101498c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u16 = cpu.r16(0xeu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.shl16((cpu.eax as u16), 1u32); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), 0xffe0u16); }
  if !cpu.cf { pc = 0x110149b3; continue; }
  pc = 0x110149a0; continue;
 }
 0x110149a0 => {
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v: u8 = 0xcu8; cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  cpu.push(0x110149a9); f_11014efc(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x110149b0; continue;
 }
 0x110149b0 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110149b3 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.ebx), v); cpu.fpop(); }
  { cpu.fpush(0.0); }
  cpu.poll(); pc = 0x110149b0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110149bc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110149bc); }
 let mut pc: u32 = 0x110149bc;
 loop { match pc {
 0x110149bc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.rf80(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u16 = cpu.r16(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.shl16((cpu.eax as u16), 1u32); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), 0xfffeu16); }
  if !cpu.cf { pc = 0x110149e3; continue; }
  pc = 0x110149d0; continue;
 }
 0x110149d0 => {
  { let v = cpu.st(0); cpu.fpush(v); }
  { let v: u8 = 0xcu8; cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  cpu.push(0x110149d9); f_11014efc(cpu);
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.ebx), v); cpu.fpop(); }
  pc = 0x110149e0; continue;
 }
 0x110149e0 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110149e3 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.ebx), v); cpu.fpop(); }
  { cpu.fpush(0.0); }
  cpu.poll(); pc = 0x110149e0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110149ec(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110149ec); }
 let mut pc: u32 = 0x110149ec;
 loop { match pc {
 0x110149ec => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.or32(cpu.edx, cpu.edx); cpu.edx = v; }
  if (cpu.sf != cpu.of) { pc = 0x11014a21; continue; }
  pc = 0x110149fc; continue;
 }
 0x110149fc => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(8))); cpu.fpush(v); }
  if cpu.zf { pc = 0x11014a0e; continue; }
  pc = 0x11014a04; continue;
 }
 0x11014a04 => {
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v: u32 = cpu.sub32(cpu.edx, 0x1u32); cpu.edx = v; }
  { let v = cpu.st(0) + cpu.rf64(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(8))); cpu.set_st(0, v); }
  if !cpu.zf { cpu.poll(); pc = 0x11014a04; continue; }
  pc = 0x11014a0e; continue;
 }
 0x11014a0e => {
  { cpu.fxam(); }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v: u16 = cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if cpu.cf { pc = 0x11014a28; continue; }
  pc = 0x11014a1d; continue;
 }
 0x11014a1d => {
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11014a21 => {
  { let v: u32 = 0x1u32; cpu.edx = v; }
  pc = 0x11014a2d; continue;
 }
 0x11014a28 => {
  { let v: u32 = 0x3u32; cpu.edx = v; }
  pc = 0x11014a2d; continue;
 }
 0x11014a2d => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.r32(0x11027e94u32); cpu.push(v); }
  { let v = cpu.r32(0x11027e90u32); cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11027d50u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11014a50); f_110166dc(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.poll(); pc = 0x11014a1d; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11014a58(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11014a58); }
 let mut pc: u32 = 0x11014a58;
 loop { match pc {
 0x11014a58 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v = cpu.rf80(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.eax); cpu.eax = v; }
  if (cpu.sf != cpu.of) { pc = 0x11014a9b; continue; }
  pc = 0x11014a68; continue;
 }
 0x11014a68 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.rf80(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.fpush(v); }
  { let v: u32 = cpu.or32(cpu.edx, cpu.edx); cpu.edx = v; }
  if cpu.zf { pc = 0x11014a88; continue; }
  pc = 0x11014a7c; continue;
 }
 0x11014a7c => {
  { let v = cpu.st(0) * cpu.st(1); cpu.set_st(0, v); }
  { let v: u32 = cpu.sub32(cpu.edx, 0xau32); cpu.edx = v; }
  { let v = cpu.rf80(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.fpush(v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  if !cpu.zf { cpu.poll(); pc = 0x11014a7c; continue; }
  pc = 0x11014a88; continue;
 }
 0x11014a88 => {
  { cpu.fxam(); }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v: u16 = cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if cpu.cf { pc = 0x11014aa2; continue; }
  pc = 0x11014a97; continue;
 }
 0x11014a97 => {
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11014a9b => {
  { let v: u32 = 0x1u32; cpu.edx = v; }
  pc = 0x11014aa7; continue;
 }
 0x11014aa2 => {
  { let v: u32 = 0x3u32; cpu.edx = v; }
  pc = 0x11014aa7; continue;
 }
 0x11014aa7 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.r32(0x11027ea0u32); cpu.push(v); }
  { let v = cpu.r32(0x11027e9cu32); cpu.push(v); }
  { let v = cpu.r32(0x11027e98u32); cpu.push(v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11027d58u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11014ad0); f_11016624(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  cpu.poll(); pc = 0x11014a97; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11014ad8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11014ad8); }
 let mut pc: u32 = 0x11014ad8;
 loop { match pc {
 0x11014ad8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0xffffffeau32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u8 = 0x0u8; cpu.w8(0xffffffeau32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u16 = 0x7ff0u16; cpu.ebx = (cpu.ebx & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.r16(0xeu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.and16((cpu.eax as u16), (cpu.ebx as u16)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if cpu.zf { pc = 0x11014b3f; continue; }
  pc = 0x11014af3; continue;
 }
 0x11014af3 => {
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x11014b10; continue; }
  pc = 0x11014af8; continue;
 }
 0x11014af8 => {
  { let v = cpu.rf64(0x10u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u16 = cpu.r16(0x16u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.and16((cpu.eax as u16), (cpu.ebx as u16)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if cpu.zf { pc = 0x11014b28; continue; }
  pc = 0x11014b04; continue;
 }
 0x11014b04 => {
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x11014b0b; continue; }
  pc = 0x11014b09; continue;
 }
 0x11014b09 => {
  pc = 0x11014b84; continue;
 }
 0x11014b0b => {
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  pc = 0x11014b33; continue;
 }
 0x11014b10 => {
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u16 = cpu.r16(0x16u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.or16((cpu.eax as u16), (cpu.eax as u16)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if (cpu.sf == cpu.of) { pc = 0x11014b35; continue; }
  pc = 0x11014b1c; continue;
 }
 0x11014b1c => {
  { let v: u32 = 0x4u32; cpu.edx = v; }
  { let v: u32 = 0x11027d68u32; cpu.ecx = v; }
  pc = 0x11014b5d; continue;
 }
 0x11014b28 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { cpu.fpush(1.0); }
  pc = 0x11014cad; continue;
 }
 0x11014b33 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x11014b35; continue;
 }
 0x11014b35 => {
  { let v: u32 = 0x3u32; cpu.edx = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x11014b5d; continue;
 }
 0x11014b3f => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u16 = cpu.r16(0x16u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.or16((cpu.eax as u16), (cpu.eax as u16)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11014b7d; continue; }
  pc = 0x11014b4a; continue;
 }
 0x11014b4a => {
  { let v: u32 = 0x1u32; cpu.edx = v; }
  if cpu.zf { pc = 0x11014b58; continue; }
  pc = 0x11014b51; continue;
 }
 0x11014b51 => {
  { let v: u32 = 0x11027e90u32; cpu.ecx = v; }
  pc = 0x11014b5d; continue;
 }
 0x11014b58 => {
  { let v: u32 = 0x11027d70u32; cpu.ecx = v; }
  pc = 0x11014b5d; continue;
 }
 0x11014b5d => {
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.push(v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11027d78u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11014b75); f_110166dc(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  pc = 0x11014cad; continue;
 }
 0x11014b7d => {
  { cpu.fpush(0.0); }
  pc = 0x11014cad; continue;
 }
 0x11014b84 => {
  {  }
  {  }
  { let v = cpu.round(cpu.st(0)); cpu.set_st(0, v); }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  {  }
  { cpu.and8(cpu.r8(0xffffffecu32.wrapping_add(cpu.ebp)), 0x20u8); }
  if cpu.zf { pc = 0x11014c1e; continue; }
  pc = 0x11014b98; continue;
 }
 0x11014b98 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x11014b9a; continue;
 }
 0x11014b9a => {
  { let a = cpu.st(0); cpu.fcom(a, 0.0); }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  {  }
  { let v: u16 = cpu.r16(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.cf { pc = 0x11014bb6; continue; }
  pc = 0x11014ba8; continue;
 }
 0x11014ba8 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = 0x11027d60u32; cpu.ecx = v; }
  cpu.poll(); pc = 0x11014b5d; continue;
 }
 0x11014bb6 => {
  cpu.push(0x11014bbb); f_110142ac(cpu);
  { let v = cpu.st(0) * cpu.rf64(0x10u32.wrapping_add(cpu.ebp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf80(0xffffffeeu32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u16 = 0x7fffu16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16) & cpu.r16(0xfffffff6u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), 0x4008u16); }
  if cpu.cf { pc = 0x11014c09; continue; }
  pc = 0x11014bcf; continue;
 }
 0x11014bcf => {
  { let v: u16 = 0xffffu16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if (!cpu.cf && !cpu.zf) { pc = 0x11014bd9; continue; }
  pc = 0x11014bd5; continue;
 }
 0x11014bd5 => {
  { let v: u16 = cpu.r16(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  pc = 0x11014bd9; continue;
 }
 0x11014bd9 => {
  { cpu.and8(cpu.r8(0xfffffff7u32.wrapping_add(cpu.ebp)), 0x80u8); }
  if !cpu.zf { pc = 0x11014bf4; continue; }
  pc = 0x11014bdf; continue;
 }
 0x11014bdf => {
  { cpu.sub16((cpu.eax as u16), 0xb172u16); }
  if cpu.cf { pc = 0x11014c09; continue; }
  pc = 0x11014be5; continue;
 }
 0x11014be5 => {
  { let v: u32 = 0x3u32; cpu.edx = v; }
  { let v: u32 = 0x11027e90u32; cpu.ecx = v; }
  cpu.poll(); pc = 0x11014b5d; continue;
 }
 0x11014bf4 => {
  { cpu.sub16((cpu.eax as u16), 0xb172u16); }
  if cpu.cf { pc = 0x11014c09; continue; }
  pc = 0x11014bfa; continue;
 }
 0x11014bfa => {
  { let v: u32 = 0x4u32; cpu.edx = v; }
  { let v: u32 = 0x11027d68u32; cpu.ecx = v; }
  cpu.poll(); pc = 0x11014b5d; continue;
 }
 0x11014c09 => {
  { let v = cpu.rf80(0xffffffeeu32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  cpu.push(0x11014c11); f_110141e1(cpu);
  { cpu.sub8(cpu.r8(0xffffffeau32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x11014c19; continue; }
  pc = 0x11014c17; continue;
 }
 0x11014c17 => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x11014c19; continue;
 }
 0x11014c19 => {
  pc = 0x11014cad; continue;
 }
 0x11014c1e => {
  { let v: u8 = 0x4u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u16 = cpu.ror16((cpu.eax as u16), (cpu.ecx & 0xff)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16).wrapping_sub(0x3ffu16); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), 0x3fu16); }
  if cpu.cf { pc = 0x11014c34; continue; }
  pc = 0x11014c2d; continue;
 }
 0x11014c2d => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  cpu.poll(); pc = 0x11014b9a; continue;
 }
 0x11014c34 => {
  { cpu.sub8((cpu.eax as u8), 0xcu8); }
  if cpu.cf { pc = 0x11014c5a; continue; }
  pc = 0x11014c38; continue;
 }
 0x11014c38 => {
  { let v = cpu.fi64(cpu.st(0)); cpu.w64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { cpu.and8(cpu.r8(0xfu32.wrapping_add(cpu.ebp)), 0x80u8); }
  if cpu.zf { cpu.poll(); pc = 0x11014b9a; continue; }
  pc = 0x11014c45; continue;
 }
 0x11014c45 => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { cpu.and8(cpu.r8(0xfffffff8u32.wrapping_add(cpu.ebp)), 0x1u8); }
  if cpu.zf { cpu.poll(); pc = 0x11014b9a; continue; }
  pc = 0x11014c51; continue;
 }
 0x11014c51 => {
  { let v: u8 = 0x1u8; cpu.w8(0xffffffeau32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x11014b9a; continue;
 }
 0x11014c5a => {
  { let v: u16 = cpu.r16(0xeu32.wrapping_add(cpu.ebp)); cpu.ebx = (cpu.ebx & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.shl16((cpu.ebx as u16), 1u32); cpu.ebx = (cpu.ebx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.ebx as u16).wrapping_sub(0x7fe0u16); cpu.ebx = (cpu.ebx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.ebx as u16); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let a = (cpu.ecx as u16); let b = (cpu.eax as u16); { let v: u16 = b; cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; } { let v: u16 = a; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; } }
  { let v: u16 = cpu.inc16((cpu.ecx as u16)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.shl16((cpu.ebx as u16), (cpu.ecx & 0xff)); cpu.ebx = (cpu.ebx & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.sar16((cpu.ebx as u16), (cpu.ecx & 0xff)); cpu.ebx = (cpu.ebx & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.dec16((cpu.ecx as u16)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let a = (cpu.ecx as u16); let b = (cpu.eax as u16); { let v: u16 = b; cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; } { let v: u16 = a; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; } }
  { cpu.sub16((cpu.ebx as u16), (cpu.edx as u16)); }
  if !cpu.zf { cpu.poll(); pc = 0x11014c38; continue; }
  pc = 0x11014c7c; continue;
 }
 0x11014c7c => {
  { let v = cpu.st(1); cpu.fpush(v); }
  { let v: u16 = cpu.r16(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u8 = cpu.r8(0x16u32.wrapping_add(cpu.ebp)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ebx as u8) & 0xfu8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8) & 0xf0u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8) | (cpu.ebx as u8); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u16 = cpu.ror16((cpu.edx as u16), (cpu.ecx & 0xff)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  pc = 0x11014c90; continue;
 }
 0x11014c90 => {
  { let v: u8 = cpu.dec8((cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if (cpu.sf != cpu.of) { pc = 0x11014c9f; continue; }
  pc = 0x11014c94; continue;
 }
 0x11014c94 => {
  { let v = cpu.st(0) * cpu.st(0); cpu.set_st(0, v); }
  { let v: u16 = cpu.shl16((cpu.edx as u16), 1u32); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  if !cpu.cf { cpu.poll(); pc = 0x11014c90; continue; }
  pc = 0x11014c9b; continue;
 }
 0x11014c9b => {
  { let v = cpu.st(0) * cpu.st(2); cpu.set_st(0, v); }
  cpu.poll(); pc = 0x11014c90; continue;
 }
 0x11014c9f => {
  { let v = cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { cpu.and8(cpu.r8(0x17u32.wrapping_add(cpu.ebp)), 0x80u8); }
  { let v = cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  if cpu.zf { pc = 0x11014cad; continue; }
  pc = 0x11014ca9; continue;
 }
 0x11014ca9 => {
  { cpu.fpush(1.0); }
  { let v = cpu.st(0) / cpu.st(1); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x11014cad; continue;
 }
 0x11014cad => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11014cb4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11014cb4); }
 let mut pc: u32 = 0x11014cb4;
 loop { match pc {
 0x11014cb4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0xfffffff2u32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u8 = 0x0u8; cpu.w8(0xfffffff2u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.rf80(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u16 = 0x7fffu16; cpu.ebx = (cpu.ebx & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.r16(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.and16((cpu.eax as u16), (cpu.ebx as u16)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if cpu.zf { pc = 0x11014d1b; continue; }
  pc = 0x11014ccf; continue;
 }
 0x11014ccf => {
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x11014cec; continue; }
  pc = 0x11014cd4; continue;
 }
 0x11014cd4 => {
  { let v = cpu.rf80(0x14u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u16 = cpu.r16(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.and16((cpu.eax as u16), (cpu.ebx as u16)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if cpu.zf { pc = 0x11014d04; continue; }
  pc = 0x11014ce0; continue;
 }
 0x11014ce0 => {
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x11014ce7; continue; }
  pc = 0x11014ce5; continue;
 }
 0x11014ce5 => {
  pc = 0x11014d63; continue;
 }
 0x11014ce7 => {
  { let v = cpu.st(0); cpu.wf80(0xfffffff6u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  pc = 0x11014d0f; continue;
 }
 0x11014cec => {
  { let v = cpu.st(0); cpu.wf80(0xfffffff6u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u16 = cpu.r16(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.or16((cpu.eax as u16), (cpu.eax as u16)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if (cpu.sf == cpu.of) { pc = 0x11014d11; continue; }
  pc = 0x11014cf8; continue;
 }
 0x11014cf8 => {
  { let v: u32 = 0x4u32; cpu.edx = v; }
  { let v: u32 = 0x11027d7cu32; cpu.ecx = v; }
  pc = 0x11014d39; continue;
 }
 0x11014d04 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { cpu.fpush(1.0); }
  pc = 0x11014e7d; continue;
 }
 0x11014d0f => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x11014d11; continue;
 }
 0x11014d11 => {
  { let v: u32 = 0x3u32; cpu.edx = v; }
  { let v: u32 = 0xfffffff6u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x11014d39; continue;
 }
 0x11014d1b => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u16 = cpu.r16(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.or16((cpu.eax as u16), (cpu.eax as u16)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11014d5c; continue; }
  pc = 0x11014d26; continue;
 }
 0x11014d26 => {
  { let v: u32 = 0x1u32; cpu.edx = v; }
  if cpu.zf { pc = 0x11014d34; continue; }
  pc = 0x11014d2d; continue;
 }
 0x11014d2d => {
  { let v: u32 = 0x11027e98u32; cpu.ecx = v; }
  pc = 0x11014d39; continue;
 }
 0x11014d34 => {
  { let v: u32 = 0x11027d86u32; cpu.ecx = v; }
  pc = 0x11014d39; continue;
 }
 0x11014d39 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.push(v); }
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.push(v); }
  { let v: u32 = 0x14u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11027d9au32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11014d54); f_11016624(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  pc = 0x11014e7d; continue;
 }
 0x11014d5c => {
  { cpu.fpush(0.0); }
  pc = 0x11014e7d; continue;
 }
 0x11014d63 => {
  {  }
  {  }
  { let v = cpu.round(cpu.st(0)); cpu.set_st(0, v); }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  {  }
  { cpu.and8(cpu.r8(0xfffffff4u32.wrapping_add(cpu.ebp)), 0x20u8); }
  if cpu.zf { pc = 0x11014dfe; continue; }
  pc = 0x11014d77; continue;
 }
 0x11014d77 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  pc = 0x11014d79; continue;
 }
 0x11014d79 => {
  { let a = cpu.st(0); cpu.fcom(a, 0.0); }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  {  }
  { let v: u16 = cpu.r16(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.cf { pc = 0x11014d95; continue; }
  pc = 0x11014d87; continue;
 }
 0x11014d87 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = 0x11027d90u32; cpu.ecx = v; }
  cpu.poll(); pc = 0x11014d39; continue;
 }
 0x11014d95 => {
  cpu.push(0x11014d9a); f_110142ac(cpu);
  { let v = cpu.rf80(0x14u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(1) * cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0xfffffff6u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u16 = cpu.r16(0xfffffffeu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u8 = ((cpu.eax >> 8) as u8) & 0x7fu8; cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { cpu.sub16((cpu.eax as u16), 0x400cu16); }
  if cpu.cf { pc = 0x11014de9; continue; }
  pc = 0x11014daf; continue;
 }
 0x11014daf => {
  { let v: u16 = 0xffffu16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if (!cpu.cf && !cpu.zf) { pc = 0x11014db9; continue; }
  pc = 0x11014db5; continue;
 }
 0x11014db5 => {
  { let v: u16 = cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  pc = 0x11014db9; continue;
 }
 0x11014db9 => {
  { cpu.and8(cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)), 0x80u8); }
  if !cpu.zf { pc = 0x11014dd4; continue; }
  pc = 0x11014dbf; continue;
 }
 0x11014dbf => {
  { cpu.sub16((cpu.eax as u16), 0xb172u16); }
  if cpu.cf { pc = 0x11014de9; continue; }
  pc = 0x11014dc5; continue;
 }
 0x11014dc5 => {
  { let v: u32 = 0x3u32; cpu.edx = v; }
  { let v: u32 = 0x11027e98u32; cpu.ecx = v; }
  cpu.poll(); pc = 0x11014d39; continue;
 }
 0x11014dd4 => {
  { cpu.sub16((cpu.eax as u16), 0xb16cu16); }
  if cpu.cf { pc = 0x11014de9; continue; }
  pc = 0x11014dda; continue;
 }
 0x11014dda => {
  { let v: u32 = 0x4u32; cpu.edx = v; }
  { let v: u32 = 0x11027d7cu32; cpu.ecx = v; }
  cpu.poll(); pc = 0x11014d39; continue;
 }
 0x11014de9 => {
  { let v = cpu.rf80(0xfffffff6u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  cpu.push(0x11014df1); f_110141e1(cpu);
  { cpu.sub8(cpu.r8(0xfffffff2u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x11014df9; continue; }
  pc = 0x11014df7; continue;
 }
 0x11014df7 => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x11014df9; continue;
 }
 0x11014df9 => {
  pc = 0x11014e7d; continue;
 }
 0x11014dfe => {
  { let v: u16 = (cpu.eax as u16).wrapping_sub(0x3fffu16); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), 0x3fu16); }
  if cpu.cf { pc = 0x11014e0f; continue; }
  pc = 0x11014e08; continue;
 }
 0x11014e08 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  cpu.poll(); pc = 0x11014d79; continue;
 }
 0x11014e0f => {
  { cpu.sub8((cpu.eax as u8), 0xcu8); }
  if cpu.cf { pc = 0x11014e35; continue; }
  pc = 0x11014e13; continue;
 }
 0x11014e13 => {
  { let v = cpu.fi64(cpu.st(0)); cpu.w64(0xfffffff6u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { cpu.and8(cpu.r8(0x11u32.wrapping_add(cpu.ebp)), 0x80u8); }
  if cpu.zf { cpu.poll(); pc = 0x11014d79; continue; }
  pc = 0x11014e20; continue;
 }
 0x11014e20 => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { cpu.and8(cpu.r8(0xfffffff6u32.wrapping_add(cpu.ebp)), 0x1u8); }
  if cpu.zf { cpu.poll(); pc = 0x11014d79; continue; }
  pc = 0x11014e2c; continue;
 }
 0x11014e2c => {
  { let v: u8 = 0x1u8; cpu.w8(0xfffffff2u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x11014d79; continue;
 }
 0x11014e35 => {
  { let v: u16 = cpu.r16(0x10u32.wrapping_add(cpu.ebp)); cpu.ebx = (cpu.ebx & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.shl16((cpu.ebx as u16), 1u32); cpu.ebx = (cpu.ebx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.ebx as u16).wrapping_sub(0x7ffeu16); cpu.ebx = (cpu.ebx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.ebx as u16); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let a = (cpu.ecx as u16); let b = (cpu.eax as u16); { let v: u16 = b; cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; } { let v: u16 = a; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; } }
  { let v: u16 = cpu.inc16((cpu.ecx as u16)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.shl16((cpu.ebx as u16), (cpu.ecx & 0xff)); cpu.ebx = (cpu.ebx & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.sar16((cpu.ebx as u16), (cpu.ecx & 0xff)); cpu.ebx = (cpu.ebx & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.dec16((cpu.ecx as u16)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let a = (cpu.ecx as u16); let b = (cpu.eax as u16); { let v: u16 = b; cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; } { let v: u16 = a; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; } }
  { cpu.sub16((cpu.ebx as u16), (cpu.edx as u16)); }
  if !cpu.zf { cpu.poll(); pc = 0x11014e13; continue; }
  pc = 0x11014e57; continue;
 }
 0x11014e57 => {
  { let v = cpu.st(1); cpu.fpush(v); }
  { let v: u16 = cpu.r16(0x1au32.wrapping_add(cpu.ebp)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.shl16((cpu.edx as u16), 1u32); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  pc = 0x11014e60; continue;
 }
 0x11014e60 => {
  { let v: u8 = cpu.dec8((cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if (cpu.sf != cpu.of) { pc = 0x11014e6f; continue; }
  pc = 0x11014e64; continue;
 }
 0x11014e64 => {
  { let v = cpu.st(0) * cpu.st(0); cpu.set_st(0, v); }
  { let v: u16 = cpu.shl16((cpu.edx as u16), 1u32); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  if !cpu.cf { cpu.poll(); pc = 0x11014e60; continue; }
  pc = 0x11014e6b; continue;
 }
 0x11014e6b => {
  { let v = cpu.st(0) * cpu.st(2); cpu.set_st(0, v); }
  cpu.poll(); pc = 0x11014e60; continue;
 }
 0x11014e6f => {
  { let v = cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { cpu.and8(cpu.r8(0x1du32.wrapping_add(cpu.ebp)), 0x80u8); }
  { let v = cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  if cpu.zf { pc = 0x11014e7d; continue; }
  pc = 0x11014e79; continue;
 }
 0x11014e79 => {
  { cpu.fpush(1.0); }
  { let v = cpu.st(0) / cpu.st(1); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x11014e7d; continue;
 }
 0x11014e7d => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11014e84(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11014e84); }
 let mut pc: u32 = 0x11014e84;
 loop { match pc {
 0x11014e84 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = 0xau32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x11014e9e; continue; }
  pc = 0x11014e99; continue;
 }
 0x11014e99 => {
  { let v = cpu.ecx; cpu.div32(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  pc = 0x11014e9e; continue;
 }
 0x11014e9e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.div32(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11014eac(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11014eac); }
 let mut pc: u32 = 0x11014eac;
 loop { match pc {
 0x11014eac => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = 0xau32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.mul32(v); }
  { let v: u32 = cpu.add32(cpu.eax, cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.edx, 0x0u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v = cpu.ecx; cpu.mul32(v); }
  { let v: u32 = cpu.add32(cpu.eax, cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.edx, 0x0u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11014edc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11014edc); }
 let mut pc: u32 = 0x11014edc;
 loop { match pc {
 0x11014edc => {
  { let v: u32 = cpu.r16(0x4u32.wrapping_add(cpu.esp)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u16 = cpu.rol16((cpu.eax as u16), (cpu.ecx & 0xff)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11014eec(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11014eec); }
 let mut pc: u32 = 0x11014eec;
 loop { match pc {
 0x11014eec => {
  { let v: u32 = cpu.r16(0x4u32.wrapping_add(cpu.esp)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u16 = cpu.ror16((cpu.eax as u16), (cpu.ecx & 0xff)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11014efc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11014efc); }
 let mut pc: u32 = 0x11014efc;
 loop { match pc {
 0x11014efc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0xfffffffeu32.wrapping_add(cpu.ebp); cpu.esp = v; }
  {  }
  { let v = cpu.fpu_control; cpu.w16(0xfffffffeu32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = 0xf3ffu16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  {  }
  { let v: u16 = cpu.r16(0xfffffffeu32.wrapping_add(cpu.ebp)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16) & (cpu.edx as u16); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u8 = cpu.or8(((cpu.eax >> 8) as u8), ((cpu.ecx >> 8) as u8)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xfffffffeu32.wrapping_add(cpu.ebp), v); }
  { cpu.fpu_control = cpu.r16(0xfffffffeu32.wrapping_add(cpu.ebp)); }
  { let v = cpu.round(cpu.st(0)); cpu.set_st(0, v); }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0xfffffffeu32.wrapping_add(cpu.ebp), v); }
  { cpu.fpu_control = cpu.r16(0xfffffffeu32.wrapping_add(cpu.ebp)); }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11014f28(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11014f28); }
 let mut pc: u32 = 0x11014f28;
 loop { match pc {
 0x11014f28 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u16 = 0x7ff0u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16) & cpu.r16(0xeu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), 0x4340u16); }
  if !cpu.cf { pc = 0x11014f45; continue; }
  pc = 0x11014f3d; continue;
 }
 0x11014f3d => {
  cpu.push(0x11014f42); f_110142ec(cpu);
  pc = 0x11014f42; continue;
 }
 0x11014f42 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11014f45 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.r32(0x11027da4u32); cpu.push(v); }
  { let v = cpu.r32(0x11027da0u32); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11027da8u32; cpu.push(v); }
  { let v = 0x5u32; cpu.push(v); }
  cpu.push(0x11014f65); f_110166dc(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.poll(); pc = 0x11014f42; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11014f6c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11014f6c); }
 let mut pc: u32 = 0x11014f6c;
 loop { match pc {
 0x11014f6c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { cpu.fpush(1.0); }
  { let v: u16 = 0x7fffu16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v: u16 = cpu.r16(0xeu32.wrapping_add(cpu.ebp)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16) & (cpu.edx as u16); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { cpu.sub16((cpu.eax as u16), 0x4086u16); }
  if !cpu.cf { pc = 0x11014fae; continue; }
  pc = 0x11014f8b; continue;
 }
 0x11014f8b => {
  { let v = cpu.st(0).abs(); cpu.set_st(0, v); }
  { cpu.sub16((cpu.eax as u16), 0x3fd6u16); }
  if cpu.cf { pc = 0x11014fe9; continue; }
  pc = 0x11014f93; continue;
 }
 0x11014f93 => {
  cpu.push(0x11014f98); f_110141e1(cpu);
  { cpu.fpush(1.0); }
  { let v = cpu.st(0) / cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { cpu.fscale(); }
  pc = 0x11014fa0; continue;
 }
 0x11014fa0 => {
  { let v = cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { cpu.and8(((cpu.edx >> 8) as u8), 0x80u8); }
  if cpu.zf { pc = 0x11014fa9; continue; }
  pc = 0x11014fa7; continue;
 }
 0x11014fa7 => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x11014fa9; continue;
 }
 0x11014fa9 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11014fae => {
  if (!cpu.cf && !cpu.zf) { pc = 0x11014fb8; continue; }
  pc = 0x11014fb0; continue;
 }
 0x11014fb0 => {
  { cpu.sub16(cpu.r16(0xcu32.wrapping_add(cpu.ebp)), 0x33ceu16); }
  if cpu.cf { cpu.poll(); pc = 0x11014f93; continue; }
  pc = 0x11014fb8; continue;
 }
 0x11014fb8 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf64(0x11027e90u32); cpu.fpush(v); }
  { cpu.and8(((cpu.edx >> 8) as u8), 0x80u8); }
  if cpu.zf { pc = 0x11014fc9; continue; }
  pc = 0x11014fc7; continue;
 }
 0x11014fc7 => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x11014fc9; continue;
 }
 0x11014fc9 => {
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11027dacu32; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  cpu.push(0x11014fe4); f_110166dc(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.poll(); pc = 0x11014fa9; continue;
 }
 0x11014fe9 => {
  { cpu.sub16((cpu.eax as u16), 0x3de0u16); }
  if cpu.cf { cpu.poll(); pc = 0x11014fa0; continue; }
  pc = 0x11014fef; continue;
 }
 0x11014fef => {
  { cpu.fpush(std::f64::consts::LOG2_E); }
  { let v = cpu.st(1) * cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = 2f64.powf(cpu.st(0)) - 1.0; cpu.set_st(0, v); }
  { cpu.fpush(1.0); }
  { let v = cpu.st(0) + cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(1) / cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { cpu.fscale(); }
  cpu.poll(); pc = 0x11014fa0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11015004(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11015004); }
 let mut pc: u32 = 0x11015004;
 loop { match pc {
 0x11015004 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0xfffffff6u32.wrapping_add(cpu.ebp); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { cpu.fpush(1.0); }
  { let v: u16 = 0x7fffu16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v: u16 = cpu.r16(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16) & (cpu.edx as u16); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v = cpu.rf80(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { cpu.sub16((cpu.eax as u16), 0x400cu16); }
  if !cpu.cf { pc = 0x11015050; continue; }
  pc = 0x11015023; continue;
 }
 0x11015023 => {
  { let v = cpu.st(0).abs(); cpu.set_st(0, v); }
  { cpu.sub16((cpu.eax as u16), 0x3ffdu16); }
  if cpu.cf { pc = 0x11015033; continue; }
  pc = 0x1101502b; continue;
 }
 0x1101502b => {
  if (!cpu.cf && !cpu.zf) { pc = 0x11015035; continue; }
  pc = 0x1101502d; continue;
 }
 0x1101502d => {
  { cpu.sub16(cpu.r16(0xeu32.wrapping_add(cpu.ebp)), 0xb168u16); }
  pc = 0x11015033; continue;
 }
 0x11015033 => {
  if cpu.cf { pc = 0x1101508e; continue; }
  pc = 0x11015035; continue;
 }
 0x11015035 => {
  cpu.push(0x1101503a); f_110140f4(cpu);
  { cpu.fpush(1.0); }
  { let v = cpu.st(0) / cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { cpu.fscale(); }
  pc = 0x11015042; continue;
 }
 0x11015042 => {
  { let v = cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { cpu.and8(((cpu.edx >> 8) as u8), 0x80u8); }
  if cpu.zf { pc = 0x1101504b; continue; }
  pc = 0x11015049; continue;
 }
 0x11015049 => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x1101504b; continue;
 }
 0x1101504b => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11015050 => {
  if (!cpu.cf && !cpu.zf) { pc = 0x1101505a; continue; }
  pc = 0x11015052; continue;
 }
 0x11015052 => {
  { cpu.sub16(cpu.r16(0xeu32.wrapping_add(cpu.ebp)), 0xb172u16); }
  if cpu.cf { cpu.poll(); pc = 0x11015035; continue; }
  pc = 0x1101505a; continue;
 }
 0x1101505a => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.rf80(0x11027e98u32); cpu.fpush(v); }
  { cpu.and8(((cpu.edx >> 8) as u8), 0x80u8); }
  if cpu.zf { pc = 0x1101506b; continue; }
  pc = 0x11015069; continue;
 }
 0x11015069 => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x1101506b; continue;
 }
 0x1101506b => {
  { let v = cpu.st(0); cpu.wf80(0xfffffff6u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.r32(0xfffffffeu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xfffffffau32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xfffffff6u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11027db4u32; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  cpu.push(0x11015089); f_11016624(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  cpu.poll(); pc = 0x1101504b; continue;
 }
 0x1101508e => {
  { cpu.sub16((cpu.eax as u16), 0x3fdeu16); }
  if cpu.cf { cpu.poll(); pc = 0x11015042; continue; }
  pc = 0x11015094; continue;
 }
 0x11015094 => {
  { cpu.fpush(std::f64::consts::LOG2_E); }
  { let v = cpu.st(1) * cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = 2f64.powf(cpu.st(0)) - 1.0; cpu.set_st(0, v); }
  { cpu.fpush(1.0); }
  { let v = cpu.st(0) + cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(1) / cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { cpu.fscale(); }
  cpu.poll(); pc = 0x11015042; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110150a8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110150a8); }
 let mut pc: u32 = 0x110150a8;
 loop { match pc {
 0x110150a8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.rf80(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u16 = 0x7fffu16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16) & cpu.r16(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), 0x403eu16); }
  if !cpu.cf { pc = 0x110150c5; continue; }
  pc = 0x110150bd; continue;
 }
 0x110150bd => {
  cpu.push(0x110150c2); f_110142ec(cpu);
  pc = 0x110150c2; continue;
 }
 0x110150c2 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110150c5 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.r32(0x11027dc4u32); cpu.push(v); }
  { let v = cpu.r32(0x11027dc0u32); cpu.push(v); }
  { let v = cpu.r32(0x11027dbcu32); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11027dc6u32; cpu.push(v); }
  { let v = 0x5u32; cpu.push(v); }
  cpu.push(0x110150eb); f_11016624(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  cpu.poll(); pc = 0x110150c2; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110150f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110150f0); }
 let mut pc: u32 = 0x110150f0;
 loop { match pc {
 0x110150f0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u16 = cpu.r16(0xeu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.shl16((cpu.eax as u16), 1u32); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if cpu.zf { pc = 0x11015103; continue; }
  pc = 0x110150ff; continue;
 }
 0x110150ff => {
  if cpu.cf { pc = 0x11015105; continue; }
  pc = 0x11015101; continue;
 }
 0x11015101 => {
  { let v = cpu.st(0).sqrt(); cpu.set_st(0, v); }
  pc = 0x11015103; continue;
 }
 0x11015103 => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11015105 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.r32(0x11027dd0u32); cpu.push(v); }
  { let v = cpu.r32(0x11027dccu32); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11027dd4u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x11015125); f_110166dc(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.poll(); pc = 0x11015103; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1101512c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1101512c); }
 let mut pc: u32 = 0x1101512c;
 loop { match pc {
 0x1101512c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.rf80(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u16 = cpu.r16(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.shl16((cpu.eax as u16), 1u32); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  if cpu.zf { pc = 0x1101513f; continue; }
  pc = 0x1101513b; continue;
 }
 0x1101513b => {
  if cpu.cf { pc = 0x11015141; continue; }
  pc = 0x1101513d; continue;
 }
 0x1101513d => {
  { let v = cpu.st(0).sqrt(); cpu.set_st(0, v); }
  pc = 0x1101513f; continue;
 }
 0x1101513f => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11015141 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.r32(0x11027de4u32); cpu.push(v); }
  { let v = cpu.r32(0x11027de0u32); cpu.push(v); }
  { let v = cpu.r32(0x11027ddcu32); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11027de6u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x11015167); f_11016624(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  cpu.poll(); pc = 0x1101513f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1101516c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1101516c); }
 let mut pc: u32 = 0x1101516c;
 loop { match pc {
 0x1101516c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.esp = v; }
  {  }
  { let v = cpu.fstatus(); cpu.w16(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  {  }
  { let v: u32 = cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11015180(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11015180); }
 let mut pc: u32 = 0x11015180;
 loop { match pc {
 0x11015180 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u16 = 0x7ff0u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16) & cpu.r16(0xeu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), 0x4340u16); }
  if !cpu.cf { pc = 0x1101519d; continue; }
  pc = 0x11015195; continue;
 }
 0x11015195 => {
  cpu.push(0x1101519a); f_110142f4(cpu);
  pc = 0x1101519a; continue;
 }
 0x1101519a => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1101519d => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.r32(0x11027df0u32); cpu.push(v); }
  { let v = cpu.r32(0x11027decu32); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11027df4u32; cpu.push(v); }
  { let v = 0x5u32; cpu.push(v); }
  cpu.push(0x110151bd); f_110166dc(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.poll(); pc = 0x1101519a; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110151c4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110151c4); }
 let mut pc: u32 = 0x110151c4;
 loop { match pc {
 0x110151c4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u8 = ((cpu.edx >> 8) as u8).wrapping_sub(((cpu.edx >> 8) as u8)); cpu.edx = (cpu.edx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u16 = cpu.r16(0xeu32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.shl16((cpu.ecx as u16), 1u32); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u8 = cpu.rcr8(((cpu.edx >> 8) as u8), 1u32); cpu.edx = (cpu.edx & 0xffff00ff) | ((v as u32) << 8); }
  { cpu.sub16((cpu.ecx as u16), 0x8080u16); }
  { let v = cpu.st(0).abs(); cpu.set_st(0, v); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11015204; continue; }
  pc = 0x110151df; continue;
 }
 0x110151df => {
  { cpu.sub16((cpu.ecx as u16), 0x7f8cu16); }
  if cpu.cf { pc = 0x1101520a; continue; }
  pc = 0x110151e6; continue;
 }
 0x110151e6 => {
  cpu.push(0x110151eb); f_110141e1(cpu);
  { cpu.fpush(1.0); }
  { let v = cpu.st(0) / cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(1); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.st(1); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0) + cpu.st(2); cpu.set_st(0, v); }
  { let v = cpu.st(1) / cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x110151fb; continue;
 }
 0x110151fb => {
  { let v: u8 = cpu.or8(((cpu.edx >> 8) as u8), ((cpu.edx >> 8) as u8)); cpu.edx = (cpu.edx & 0xffff00ff) | ((v as u32) << 8); }
  if !cpu.sf { pc = 0x11015201; continue; }
  pc = 0x110151ff; continue;
 }
 0x110151ff => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x11015201; continue;
 }
 0x11015201 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11015204 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { cpu.fpush(1.0); }
  cpu.poll(); pc = 0x110151fb; continue;
 }
 0x1101520a => {
  { cpu.sub16((cpu.ecx as u16), 0x7bc0u16); }
  if cpu.cf { cpu.poll(); pc = 0x110151fb; continue; }
  pc = 0x11015211; continue;
 }
 0x11015211 => {
  { cpu.fpush(1.0); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { cpu.fscale(); }
  { cpu.fpush(std::f64::consts::LOG2_E); }
  { let v = cpu.st(1) * cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = 2f64.powf(cpu.st(0)) - 1.0; cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { cpu.fpush(1.0); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0) + cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(1) / cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  cpu.poll(); pc = 0x110151fb; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1101522c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1101522c); }
 let mut pc: u32 = 0x1101522c;
 loop { match pc {
 0x1101522c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.rf80(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u8 = ((cpu.edx >> 8) as u8).wrapping_sub(((cpu.edx >> 8) as u8)); cpu.edx = (cpu.edx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u16 = cpu.r16(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.shl16((cpu.ecx as u16), 1u32); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u8 = cpu.rcr8(((cpu.edx >> 8) as u8), 1u32); cpu.edx = (cpu.edx & 0xffff00ff) | ((v as u32) << 8); }
  { cpu.sub16((cpu.ecx as u16), 0x8008u16); }
  { let v = cpu.st(0).abs(); cpu.set_st(0, v); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1101526c; continue; }
  pc = 0x11015247; continue;
 }
 0x11015247 => {
  { cpu.sub16((cpu.ecx as u16), 0x7ff8u16); }
  if cpu.cf { pc = 0x11015272; continue; }
  pc = 0x1101524e; continue;
 }
 0x1101524e => {
  cpu.push(0x11015253); f_110141e1(cpu);
  { cpu.fpush(1.0); }
  { let v = cpu.st(0) / cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(1); cpu.fpush(v); }
  { let v = cpu.st(0) - cpu.st(1); cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0) + cpu.st(2); cpu.set_st(0, v); }
  { let v = cpu.st(1) / cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x11015263; continue;
 }
 0x11015263 => {
  { let v: u8 = cpu.or8(((cpu.edx >> 8) as u8), ((cpu.edx >> 8) as u8)); cpu.edx = (cpu.edx & 0xffff00ff) | ((v as u32) << 8); }
  if !cpu.sf { pc = 0x11015269; continue; }
  pc = 0x11015267; continue;
 }
 0x11015267 => {
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x11015269; continue;
 }
 0x11015269 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1101526c => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { cpu.fpush(1.0); }
  cpu.poll(); pc = 0x11015263; continue;
 }
 0x11015272 => {
  { cpu.sub16((cpu.ecx as u16), 0x7fbcu16); }
  if cpu.cf { cpu.poll(); pc = 0x11015263; continue; }
  pc = 0x11015279; continue;
 }
 0x11015279 => {
  { cpu.fpush(1.0); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { cpu.fscale(); }
  { cpu.fpush(std::f64::consts::LOG2_E); }
  { let v = cpu.st(1) * cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = 2f64.powf(cpu.st(0)) - 1.0; cpu.set_st(0, v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { cpu.fpush(1.0); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0) + cpu.st(1); cpu.set_st(0, v); }
  { let v = cpu.st(1) / cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  cpu.poll(); pc = 0x11015263; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11015294(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11015294); }
 let mut pc: u32 = 0x11015294;
 loop { match pc {
 0x11015294 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.rf80(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u16 = 0x7fffu16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16) & cpu.r16(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), 0x403eu16); }
  if !cpu.cf { pc = 0x110152b1; continue; }
  pc = 0x110152a9; continue;
 }
 0x110152a9 => {
  cpu.push(0x110152ae); f_110142f4(cpu);
  pc = 0x110152ae; continue;
 }
 0x110152ae => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110152b1 => {
  { let v = cpu.st(0); cpu.set_st(0, v); cpu.fpop(); }
  { let v = cpu.r32(0x11027e00u32); cpu.push(v); }
  { let v = cpu.r32(0x11027dfcu32); cpu.push(v); }
  { let v = cpu.r32(0x11027df8u32); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11027e02u32; cpu.push(v); }
  { let v = 0x5u32; cpu.push(v); }
  cpu.push(0x110152d7); f_11016624(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  cpu.poll(); pc = 0x110152ae; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110152dc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110152dc); }
 let mut pc: u32 = 0x110152dc;
 loop { match pc {
 0x110152dc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x110152ea; continue; }
  pc = 0x110152e6; continue;
 }
 0x110152e6 => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  pc = 0x110152ee; continue;
 }
 0x110152ea => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.neg32(cpu.edx); cpu.edx = v; }
  pc = 0x110152ee; continue;
 }
 0x110152ee => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110152f4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110152f4); }
 let mut pc: u32 = 0x110152f4;
 loop { match pc {
 0x110152f4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11015302); f_11016184(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11015308(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11015308); }
 let mut pc: u32 = 0x11015308;
 loop { match pc {
 0x11015308 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x11015312; continue;
 }
 0x11015312 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = (cpu.eax as u8) as i8 as i32 as u32; cpu.ebx = v; }
  { cpu.and8(cpu.r8(0x11027975u32.wrapping_add(cpu.ebx)), 0x1u8); }
  if !cpu.zf { cpu.poll(); pc = 0x11015312; continue; }
  pc = 0x11015321; continue;
 }
 0x11015321 => {
  { cpu.sub8((cpu.eax as u8), 0x2bu8); }
  if cpu.zf { pc = 0x11015329; continue; }
  pc = 0x11015325; continue;
 }
 0x11015325 => {
  { cpu.sub8((cpu.eax as u8), 0x2du8); }
  if !cpu.zf { pc = 0x11015338; continue; }
  pc = 0x11015329; continue;
 }
 0x11015329 => {
  { cpu.sub8((cpu.eax as u8), 0x2du8); }
  { let v: u8 = (cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  pc = 0x1101534c; continue;
 }
 0x11015338 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x1101534c; continue;
 }
 0x1101533c => {
  { let v: u32 = (cpu.eax as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx.wrapping_add(0xffffffd0u32); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  pc = 0x1101534c; continue;
 }
 0x1101534c => {
  { cpu.sub8((cpu.eax as u8), 0x30u8); }
  if (cpu.sf != cpu.of) { pc = 0x11015354; continue; }
  pc = 0x11015350; continue;
 }
 0x11015350 => {
  { cpu.sub8((cpu.eax as u8), 0x39u8); }
  if (cpu.zf || cpu.sf != cpu.of) { cpu.poll(); pc = 0x1101533c; continue; }
  pc = 0x11015354; continue;
 }
 0x11015354 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x1101535e; continue; }
  pc = 0x11015358; continue;
 }
 0x11015358 => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  pc = 0x11015360; continue;
 }
 0x1101535e => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  pc = 0x11015360; continue;
 }
 0x11015360 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11015364(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11015364); }
 let mut pc: u32 = 0x11015364;
 loop { match pc {
 0x11015364 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11015370); f_11015308(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11015374(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11015374); }
 let mut pc: u32 = 0x11015374;
 loop { match pc {
 0x11015374 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11015382); f_1101611c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11015388(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11015388); }
 let mut pc: u32 = 0x11015388;
 loop { match pc {
 0x11015388 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11015399); f_110143f8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf80(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u16 = cpu.r16(0x8u32.wrapping_add(cpu.ebx)); cpu.esi = (cpu.esi & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.esi as u16), 0x2u16); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x110153cc; continue; }
  pc = 0x110153a7; continue;
 }
 0x110153a7 => {
  { cpu.sub16((cpu.esi as u16), 0x2u16); }
  if !cpu.zf { pc = 0x110153b5; continue; }
  pc = 0x110153ad; continue;
 }
 0x110153ad => {
  { let v = cpu.rf80(0x11027e16u32); cpu.fpush(v); }
  pc = 0x110153e0; continue;
 }
 0x110153b5 => {
  { cpu.and16((cpu.esi as u16), (cpu.esi as u16)); }
  if !cpu.zf { pc = 0x110153bf; continue; }
  pc = 0x110153ba; continue;
 }
 0x110153ba => {
  { let v = cpu.rf80(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  pc = 0x110153e0; continue;
 }
 0x110153bf => {
  { let v = cpu.rf80(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.rf80(0x11027e0cu32); cpu.fpush(v); }
  { let v = cpu.st(1) * cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  pc = 0x110153e0; continue;
 }
 0x110153cc => {
  { let v: u32 = (cpu.esi as u16) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0xffffff6du32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110153da); f_11016788(cpu);
  { let v = cpu.rf80(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(1) * cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x110153e0; continue;
 }
 0x110153e0 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110153e8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110153e8); }
 let mut pc: u32 = 0x110153e8;
 loop { match pc {
 0x110153e8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff4u32); cpu.esp = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u16 = cpu.r16(0x8u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u16 = (cpu.edx as u16) & 0x7fffu16; cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.and16((cpu.edx as u16), (cpu.edx as u16)); }
  if !cpu.zf { pc = 0x1101541a; continue; }
  pc = 0x11015407; continue;
 }
 0x11015407 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x110154ae; continue;
 }
 0x1101541a => {
  { cpu.sub16((cpu.edx as u16), 0x7fffu16); }
  if !cpu.zf { pc = 0x1101546e; continue; }
  pc = 0x11015421; continue;
 }
 0x11015421 => {
  { cpu.sub16(cpu.r16(0x6u32.wrapping_add(cpu.eax)), 0x8000u16); }
  if !cpu.zf { pc = 0x1101545b; continue; }
  pc = 0x11015429; continue;
 }
 0x11015429 => {
  { cpu.sub16(cpu.r16(0x4u32.wrapping_add(cpu.eax)), 0x0u16); }
  if !cpu.zf { pc = 0x1101545b; continue; }
  pc = 0x11015430; continue;
 }
 0x11015430 => {
  { cpu.sub16(cpu.r16(0x2u32.wrapping_add(cpu.eax)), 0x0u16); }
  if !cpu.zf { pc = 0x1101545b; continue; }
  pc = 0x11015437; continue;
 }
 0x11015437 => {
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.eax)), 0x0u16); }
  if !cpu.zf { pc = 0x1101545b; continue; }
  pc = 0x1101543d; continue;
 }
 0x1101543d => {
  { cpu.and8(cpu.r8(0x9u32.wrapping_add(cpu.eax)), 0x80u8); }
  if cpu.zf { pc = 0x1101544b; continue; }
  pc = 0x11015443; continue;
 }
 0x11015443 => {
  { let v = cpu.rf64(0x110154c8u32); cpu.fpush(v); }
  pc = 0x11015451; continue;
 }
 0x1101544b => {
  { let v = cpu.rf64(0x110154d0u32); cpu.fpush(v); }
  pc = 0x11015451; continue;
 }
 0x11015451 => {
  { let v = cpu.st(0); cpu.wf80(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = 0x1u32; cpu.ebx = v; }
  pc = 0x110154ae; continue;
 }
 0x1101545b => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x2u32; cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x110154ae; continue;
 }
 0x1101546e => {
  { let v: u32 = (cpu.edx as u16) as u32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0xffffbfc5u32); cpu.edx = v; }
  { let v: u32 = cpu.neg32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.imul2_32(cpu.edx, 0x4d10u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { let v: u32 = cpu.sar32(cpu.ebx, 16u32); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1101548a; continue; }
  pc = 0x11015488; continue;
 }
 0x11015488 => {
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  pc = 0x1101548a; continue;
 }
 0x1101548a => {
  { cpu.sub32(cpu.ebx, 0x90u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { cpu.poll(); pc = 0x1101545b; continue; }
  pc = 0x11015492; continue;
 }
 0x11015492 => {
  { cpu.sub32(cpu.ebx, 0xffffff94u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x1101543d; continue; }
  pc = 0x11015497; continue;
 }
 0x11015497 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1101549d); f_11016788(cpu);
  { let v = cpu.rf80(0x8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(1) * cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.neg32(cpu.ebx); cpu.ebx = v; }
  { let v = cpu.st(0); cpu.wf80(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.ebx.wrapping_add(0x93u32); cpu.ebx = v; }
  pc = 0x110154ae; continue;
 }
 0x110154ae => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110154b8); f_11014400(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110154d8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110154d8); }
 let mut pc: u32 = 0x110154d8;
 loop { match pc {
 0x110154d8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110154e6); f_110143f8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff4u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x110154f2); f_11014894(cpu);
  { let v: u32 = cpu.r16(0x8u32.wrapping_add(cpu.ebx)) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0xffffff6du32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = (cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1101550c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1101550c); }
 let mut pc: u32 = 0x1101550c;
 loop { match pc {
 0x1101550c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u16 = cpu.r16(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.ecx as u16).wrapping_add(0x93u16); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x8u32.wrapping_add(cpu.eax), v); }
  { cpu.sub16((cpu.ecx as u16), 0xffu16); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11015539; continue; }
  pc = 0x11015531; continue;
 }
 0x11015531 => {
  { let v: u16 = 0x1u16; cpu.w16(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11015539 => {
  { cpu.sub16(cpu.r16(0x8u32.wrapping_add(cpu.eax)), 0x3u16); }
  if (cpu.sf == cpu.of) { pc = 0x1101554a; continue; }
  pc = 0x11015540; continue;
 }
 0x11015540 => {
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u16 = 0x0u16; cpu.w16(0x8u32.wrapping_add(cpu.eax), v); }
  pc = 0x1101554a; continue;
 }
 0x1101554a => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1101554c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1101554c); }
 let mut pc: u32 = 0x1101554c;
 loop { match pc {
 0x1101554c => {
  { let v = 0x11027e30u32; cpu.push(v); }
  cpu.push(0x11015556); f_11019d78(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11015558(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11015558); }
 let mut pc: u32 = 0x11015558;
 loop { match pc {
 0x11015558 => {
  { let v = 0x11027e5bu32; cpu.push(v); }
  cpu.push(0x11015562); f_11019d78(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11015564(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11015564); }
 let mut pc: u32 = 0x11015564;
 loop { match pc {
 0x11015564 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = 0x1102af20u32; cpu.esi = v; }
  { let v = 0x6u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, 0x1u32); }
  { let v = cpu.eax; cpu.push(v); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11015582; continue; }
  pc = 0x1101557d; continue;
 }
 0x1101557d => {
  { let v: u32 = 0x1u32; cpu.ebx = v; }
  pc = 0x11015582; continue;
 }
 0x11015582 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1101558c); f_11016350(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1101559c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1101559c); }
 let mut pc: u32 = 0x1101559c;
 loop { match pc {
 0x1101559c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = 0x1102af20u32; cpu.esi = v; }
  { let v = 0x6u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v = cpu.eax; cpu.push(v); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110155b8; continue; }
  pc = 0x110155b4; continue;
 }
 0x110155b4 => {
  { let v: u32 = cpu.neg32(cpu.ebx); cpu.ebx = v; }
  pc = 0x110155ba; continue;
 }
 0x110155b8 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x110155ba; continue;
 }
 0x110155ba => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110155c4); f_11016350(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110155d4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110155d4); }
 let mut pc: u32 = 0x110155d4;
 loop { match pc {
 0x110155d4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = 0x6u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x67u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110155ef); f_11013fe8(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110155fc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110155fc); }
 let mut pc: u32 = 0x110155fc;
 loop { match pc {
 0x110155fc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1101560c; continue; }
  pc = 0x11015606; continue;
 }
 0x11015606 => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.neg32(cpu.edx); cpu.edx = v; }
  pc = 0x1101560e; continue;
 }
 0x1101560c => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  pc = 0x1101560e; continue;
 }
 0x1101560e => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11015614(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11015614); }
 let mut pc: u32 = 0x11015614;
 loop { match pc {
 0x11015614 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff0u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x1101562c; continue; }
  pc = 0x11015622; continue;
 }
 0x11015622 => {
  { let v: u16 = 0x407eu16; cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u16 = 0x3f6au16; cpu.esi = (cpu.esi & 0xffff0000) | v as u32; }
  pc = 0x11015634; continue;
 }
 0x1101562c => {
  { let v: u16 = 0x43feu16; cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u16 = 0x3bcdu16; cpu.esi = (cpu.esi & 0xffff0000) | v as u32; }
  pc = 0x11015634; continue;
 }
 0x11015634 => {
  { let v: u32 = 0xcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u16 = cpu.r16(0x8u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { let v: u16 = (cpu.ebx as u16) & 0x8000u16; cpu.ebx = (cpu.ebx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.edx as u16) & 0x7fffu16; cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.edx as u16), 0x7fffu16); }
  if !cpu.zf { pc = 0x11015656; continue; }
  pc = 0x1101564e; continue;
 }
 0x1101564e => {
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  pc = 0x11015703; continue;
 }
 0x11015656 => {
  { cpu.sub16((cpu.ecx as u16), (cpu.edx as u16)); }
  if !cpu.cf { pc = 0x11015669; continue; }
  pc = 0x1101565b; continue;
 }
 0x1101565b => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110156e5; continue;
 }
 0x11015669 => {
  { cpu.sub16((cpu.ecx as u16), (cpu.edx as u16)); }
  if !cpu.zf { pc = 0x110156bf; continue; }
  pc = 0x1101566e; continue;
 }
 0x1101566e => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x11015677); f_11013fc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = 0xc00u32; cpu.push(v); }
  { let v = 0xc00u32; cpu.push(v); }
  cpu.push(0x1101568c); f_11013fc0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x110156a3; continue; }
  pc = 0x11015695; continue;
 }
 0x11015695 => {
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf32(0xfffffff0u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  pc = 0x110156a9; continue;
 }
 0x110156a3 => {
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  pc = 0x110156a9; continue;
 }
 0x110156a9 => {
  { let v = 0xc00u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110156b7); f_11013fc0(cpu);
  { let v = cpu.rf64(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x11015703; continue;
 }
 0x110156bf => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.ecx as u16) | (cpu.edx as u16); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.ecx as u16) | cpu.r16(0x2u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.ecx as u16) | cpu.r16(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.or16((cpu.ecx as u16), cpu.r16(0x6u32.wrapping_add(cpu.eax))); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  if !cpu.zf { pc = 0x110156d8; continue; }
  pc = 0x110156d3; continue;
 }
 0x110156d3 => {
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  pc = 0x11015703; continue;
 }
 0x110156d8 => {
  { cpu.sub16((cpu.esi as u16), (cpu.edx as u16)); }
  if (cpu.cf || cpu.zf) { pc = 0x11015700; continue; }
  pc = 0x110156dd; continue;
 }
 0x110156dd => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110156e5; continue;
 }
 0x110156e5 => {
  { let v: u32 = 0x22u32; cpu.w32(0x11028340u32, v); }
  { cpu.and16((cpu.ebx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x110156fb; continue; }
  pc = 0x110156f4; continue;
 }
 0x110156f4 => {
  { let v = cpu.rf64(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  pc = 0x11015703; continue;
 }
 0x110156fb => {
  { let v = cpu.rf64(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  pc = 0x11015703; continue;
 }
 0x11015700 => {
  { let v = cpu.rf80(0xcu32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  pc = 0x11015703; continue;
 }
 0x11015703 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1101570c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1101570c); }
 let mut pc: u32 = 0x1101570c;
 loop { match pc {
 0x1101570c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffdcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.edi, 0x2u32); }
  if (cpu.sf != cpu.of) { pc = 0x11015770; continue; }
  pc = 0x11015723; continue;
 }
 0x11015723 => {
  { cpu.sub32(cpu.edi, 0x24u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11015770; continue; }
  pc = 0x11015728; continue;
 }
 0x11015728 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf == cpu.of) { pc = 0x11015738; continue; }
  pc = 0x1101572c; continue;
 }
 0x1101572c => {
  { cpu.sub8(cpu.r8(0x14u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x11015738; continue; }
  pc = 0x11015732; continue;
 }
 0x11015732 => {
  { let v: u8 = 0x2du8; cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.neg32(cpu.esi); cpu.esi = v; }
  pc = 0x11015738; continue;
 }
 0x11015738 => {
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  pc = 0x1101573b; continue;
 }
 0x1101573b => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v = cpu.edi; cpu.div32(v); }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v = cpu.edi; cpu.div32(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x1101573b; continue; }
  pc = 0x11015750; continue;
 }
 0x11015750 => {
  pc = 0x11015769; continue;
 }
 0x11015752 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0xau8); }
  if (cpu.sf == cpu.of) { pc = 0x11015761; continue; }
  pc = 0x11015759; continue;
 }
 0x11015759 => {
  { let v: u32 = cpu.eax.wrapping_add(0x30u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x11015769; continue;
 }
 0x11015761 => {
  { let v: u8 = (cpu.eax as u8).wrapping_add(cpu.r8(0x18u32.wrapping_add(cpu.ebp))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0xf6u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x11015769; continue;
 }
 0x11015769 => {
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if !cpu.zf { cpu.poll(); pc = 0x11015752; continue; }
  pc = 0x11015770; continue;
 }
 0x11015770 => {
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11015780(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11015780); }
 let mut pc: u32 = 0x11015780;
 loop { match pc {
 0x11015780 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0x61u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11015796); f_1101570c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1101579c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1101579c); }
 let mut pc: u32 = 0x1101579c;
 loop { match pc {
 0x1101579c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.eax, 0xau32); }
  { let v = 0x61u32; cpu.push(v); }
  { let v: u8 = (cpu.zf) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx & 0x1u32; cpu.ecx = v; }
  { cpu.sub32(cpu.eax, 0xau32); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  if !cpu.zf { pc = 0x110157bf; continue; }
  pc = 0x110157bb; continue;
 }
 0x110157bb => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  pc = 0x110157c1; continue;
 }
 0x110157bf => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  pc = 0x110157c1; continue;
 }
 0x110157c1 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110157c7); f_1101570c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110157cc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110157cc); }
 let mut pc: u32 = 0x110157cc;
 loop { match pc {
 0x110157cc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0x61u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110157e4); f_1101570c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110157ec(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110157ec); }
 let mut pc: u32 = 0x110157ec;
 loop { match pc {
 0x110157ec => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = 0x61u32; cpu.push(v); }
  { cpu.sub32(cpu.eax, 0xau32); }
  { let v: u8 = (cpu.zf) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1101580c); f_1101570c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11015814(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11015814); }
 let mut pc: u32 = 0x11015814;
 loop { match pc {
 0x11015814 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x4u32); }
  if !cpu.zf { pc = 0x1101582e; continue; }
  pc = 0x1101581f; continue;
 }
 0x1101581f => {
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1101582e => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x5u32); }
  if !cpu.zf { pc = 0x1101583a; continue; }
  pc = 0x11015833; continue;
 }
 0x11015833 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1101583a => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11015840(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11015840); }
 let mut pc: u32 = 0x11015840;
 loop { match pc {
 0x11015840 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x4u32); }
  if !cpu.zf { pc = 0x1101585e; continue; }
  pc = 0x1101584b; continue;
 }
 0x1101584b => {
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.eax), v); }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x24u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1101585e => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x5u32); }
  if !cpu.zf { pc = 0x1101586a; continue; }
  pc = 0x11015863; continue;
 }
 0x11015863 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1101586a => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11015870(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11015870); }
 let mut pc: u32 = 0x11015870;
 loop { match pc {
 0x11015870 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x11027eb8u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x11027ebcu32, v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1101588c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1101588c); }
 let mut pc: u32 = 0x1101588c;
 loop { match pc {
 0x1101588c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11015898); f_11016788(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1101589c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1101589c); }
 let mut pc: u32 = 0x1101589c;
 loop { match pc {
 0x1101589c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110158a8); f_11016788(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110158ac(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110158ac); }
 let mut pc: u32 = 0x110158ac;
 loop { match pc {
 0x110158ac => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x11027f04u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x11027f08u32, v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110158c4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110158c4); }
 let mut pc: u32 = 0x110158c4;
 loop { match pc {
 0x110158c4 => {
  { let v: u32 = cpu.imul2_32(cpu.r32(0x11027f04u32), 0x15a4e35u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x11027f04u32, v); }
  { let v: u32 = cpu.shr32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0x7fffu32); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110158e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110158e0); }
 let mut pc: u32 = 0x110158e0;
 loop { match pc {
 0x110158e0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11027f08u32); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x11027f04u32); cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x15a4u32; cpu.ecx = v; }
  { let v: u32 = 0x4e35u32; cpu.ebx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11015900; continue; }
  pc = 0x110158fe; continue;
 }
 0x110158fe => {
  { let v = cpu.ebx; cpu.mul32(v); }
  pc = 0x11015900; continue;
 }
 0x11015900 => {
  { let a = cpu.ecx; let b = cpu.eax; { let v: u32 = b; cpu.ecx = v; } { let v: u32 = a; cpu.eax = v; } }
  { let v = cpu.esi; cpu.mul32(v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let a = cpu.esi; let b = cpu.eax; { let v: u32 = b; cpu.esi = v; } { let v: u32 = a; cpu.eax = v; } }
  { let v = cpu.ebx; cpu.mul32(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x1u32); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.edx, 0x0u32); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x11027f04u32, v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0x7fffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x11027f08u32, v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1101592c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1101592c); }
 let mut pc: u32 = 0x1101592c;
 loop { match pc {
 0x1101592c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub8((cpu.ecx as u8), 0x47u8); }
  if cpu.zf { pc = 0x1101594d; continue; }
  pc = 0x1101593d; continue;
 }
 0x1101593d => {
  { cpu.sub8((cpu.ecx as u8), 0x67u8); }
  if !cpu.zf { pc = 0x11015953; continue; }
  pc = 0x11015942; continue;
 }
 0x11015942 => {
  pc = 0x1101594d; continue;
 }
 0x11015944 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if cpu.cf { pc = 0x1101594d; continue; }
  pc = 0x11015949; continue;
 }
 0x11015949 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1101594d => {
  { cpu.sub8(cpu.r8(0xffffffffu32.wrapping_add(cpu.eax)), 0x30u8); }
  if cpu.zf { cpu.poll(); pc = 0x11015944; continue; }
  pc = 0x11015953; continue;
 }
 0x11015953 => {
  { let v: u32 = cpu.r32(0x11026d20u32); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), cpu.r8(0xffffffffu32.wrapping_add(cpu.eax))); }
  if !cpu.zf { pc = 0x11015961; continue; }
  pc = 0x11015960; continue;
 }
 0x11015960 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  pc = 0x11015961; continue;
 }
 0x11015961 => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11015964(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11015964); }
 let mut pc: u32 = 0x11015964;
 loop { match pc {
 0x11015964 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffc8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x11026d20u32); cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0xfffffff6u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x28u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11015984; continue; }
  pc = 0x1101597d; continue;
 }
 0x1101597d => {
  { let v: u32 = 0x28u32; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11015984; continue;
 }
 0x11015984 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8) & 0xdfu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xfffffff7u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub8((cpu.eax as u8), 0x46u8); }
  if !cpu.zf { pc = 0x110159a8; continue; }
  pc = 0x11015996; continue;
 }
 0x11015996 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.neg32(cpu.edi); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110159c0; continue; }
  pc = 0x1101599f; continue;
 }
 0x1101599f => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x110159c0; continue;
 }
 0x110159a8 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x110159b6; continue; }
  pc = 0x110159af; continue;
 }
 0x110159af => {
  { let v: u32 = 0x1u32; cpu.edi = v; }
  pc = 0x110159c0; continue;
 }
 0x110159b6 => {
  { cpu.sub8(cpu.r8(0xfffffff7u32.wrapping_add(cpu.ebp)), 0x45u8); }
  if !cpu.zf { pc = 0x110159c0; continue; }
  pc = 0x110159bc; continue;
 }
 0x110159bc => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x110159c0; continue;
 }
 0x110159c0 => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110159d6); f_11016350(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.esi, 0x7fffu32); }
  if !cpu.zf { pc = 0x11015a1e; continue; }
  pc = 0x110159e6; continue;
 }
 0x110159e6 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x110159f3; continue; }
  pc = 0x110159ec; continue;
 }
 0x110159ec => {
  { let v: u32 = 0x11027f0cu32; cpu.eax = v; }
  pc = 0x110159f8; continue;
 }
 0x110159f3 => {
  { let v: u32 = 0x11027f11u32; cpu.eax = v; }
  pc = 0x110159f8; continue;
 }
 0x110159f8 => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let a = cpu.edi; let b = cpu.esi; { let v: u32 = b; cpu.edi = v; } { let v: u32 = a; cpu.esi = v; } }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  pc = 0x11015bdd; continue;
 }
 0x11015a1e => {
  { cpu.sub32(cpu.esi, 0x7ffeu32); }
  if !cpu.zf { pc = 0x11015a5e; continue; }
  pc = 0x11015a26; continue;
 }
 0x11015a26 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11015a33; continue; }
  pc = 0x11015a2c; continue;
 }
 0x11015a2c => {
  { let v: u32 = 0x11027f16u32; cpu.eax = v; }
  pc = 0x11015a38; continue;
 }
 0x11015a33 => {
  { let v: u32 = 0x11027f1bu32; cpu.eax = v; }
  pc = 0x11015a38; continue;
 }
 0x11015a38 => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let a = cpu.edi; let b = cpu.esi; { let v: u32 = b; cpu.edi = v; } { let v: u32 = a; cpu.esi = v; } }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  pc = 0x11015bdd; continue;
 }
 0x11015a5e => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11015a68; continue; }
  pc = 0x11015a64; continue;
 }
 0x11015a64 => {
  { let v: u8 = 0x2du8; cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x11015a68; continue;
 }
 0x11015a68 => {
  { cpu.sub8(cpu.r8(0xfffffff7u32.wrapping_add(cpu.ebp)), 0x46u8); }
  if cpu.zf { pc = 0x11015a99; continue; }
  pc = 0x11015a6e; continue;
 }
 0x11015a6e => {
  { cpu.sub8(cpu.r8(0xfffffff7u32.wrapping_add(cpu.ebp)), 0x47u8); }
  if !cpu.zf { pc = 0x11015b29; continue; }
  pc = 0x11015a78; continue;
 }
 0x11015a78 => {
  { cpu.sub32(cpu.esi, 0xfffffffdu32); }
  if (cpu.sf != cpu.of) { pc = 0x11015b29; continue; }
  pc = 0x11015a81; continue;
 }
 0x11015a81 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x11015a8e; continue; }
  pc = 0x11015a87; continue;
 }
 0x11015a87 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x11015a91; continue;
 }
 0x11015a8e => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x11015a91; continue;
 }
 0x11015a91 => {
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11015b29; continue; }
  pc = 0x11015a99; continue;
 }
 0x11015a99 => {
  { cpu.sub32(cpu.esi, 0x28u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11015b29; continue; }
  pc = 0x11015aa2; continue;
 }
 0x11015aa2 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11015abd; continue; }
  pc = 0x11015aa6; continue;
 }
 0x11015aa6 => {
  { let v: u8 = 0x30u8; cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u8 = cpu.r8(0xfffffff6u32.wrapping_add(cpu.ebp)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11015abd; continue; }
  pc = 0x11015ab4; continue;
 }
 0x11015ab4 => {
  { let v: u8 = 0x30u8; cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { cpu.poll(); pc = 0x11015ab4; continue; }
  pc = 0x11015abd; continue;
 }
 0x11015abd => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  pc = 0x11015ad2; continue;
 }
 0x11015ac4 => {
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  if !cpu.zf { pc = 0x11015ad1; continue; }
  pc = 0x11015aca; continue;
 }
 0x11015aca => {
  { let v: u8 = cpu.r8(0xfffffff6u32.wrapping_add(cpu.ebp)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x11015ad1; continue;
 }
 0x11015ad1 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x11015ad2; continue;
 }
 0x11015ad2 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x11015ac4; continue; }
  pc = 0x11015ad8; continue;
 }
 0x11015ad8 => {
  { let v: u32 = cpu.edi.wrapping_add(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0xcu32.wrapping_add(cpu.ebp))); }
  if (cpu.sf == cpu.of) { pc = 0x11015afc; continue; }
  pc = 0x11015ae0; continue;
 }
 0x11015ae0 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.edi); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.edi); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x30u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11015af2); f_11002b9c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.edi); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  if cpu.zf { pc = 0x11015b18; continue; }
  pc = 0x11015afa; continue;
 }
 0x11015afa => {
  pc = 0x11015b18; continue;
 }
 0x11015afc => {
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  if cpu.zf { pc = 0x11015b18; continue; }
  pc = 0x11015aff; continue;
 }
 0x11015aff => {
  { cpu.sub8(cpu.r8(0x18u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x11015b18; continue; }
  pc = 0x11015b05; continue;
 }
 0x11015b05 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = cpu.r8(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11015b13); f_1101592c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x11015b18; continue;
 }
 0x11015b18 => {
  { cpu.sub32(cpu.ebx, cpu.r32(0x10u32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { pc = 0x11015b21; continue; }
  pc = 0x11015b1d; continue;
 }
 0x11015b1d => {
  { let v: u8 = 0x30u8; cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x11015b21; continue;
 }
 0x11015b21 => {
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x11015bdd; continue;
 }
 0x11015b29 => {
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x11015b68; continue; }
  pc = 0x11015b39; continue;
 }
 0x11015b39 => {
  { let v: u8 = cpu.r8(0xfffffff6u32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x11015b4d; continue; }
  pc = 0x11015b43; continue;
 }
 0x11015b43 => {
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x11015b43; continue; }
  pc = 0x11015b4d; continue;
 }
 0x11015b4d => {
  { cpu.sub8(cpu.r8(0x18u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x11015b74; continue; }
  pc = 0x11015b53; continue;
 }
 0x11015b53 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = cpu.r8(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11015b61); f_1101592c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x11015b74; continue;
 }
 0x11015b68 => {
  { cpu.sub8(cpu.r8(0x18u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x11015b74; continue; }
  pc = 0x11015b6e; continue;
 }
 0x11015b6e => {
  { let v: u8 = cpu.r8(0xfffffff6u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x11015b74; continue;
 }
 0x11015b74 => {
  { let v: u8 = cpu.r8(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8) & 0x20u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8) | 0x45u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  if !cpu.sf { pc = 0x11015b8b; continue; }
  pc = 0x11015b83; continue;
 }
 0x11015b83 => {
  { let v: u32 = cpu.neg32(cpu.esi); cpu.esi = v; }
  { let v: u8 = 0x2du8; cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x11015b8f; continue;
 }
 0x11015b8b => {
  { let v: u8 = 0x2bu8; cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x11015b8f; continue;
 }
 0x11015b8f => {
  { cpu.sub32(cpu.esi, 0x3e8u32); }
  if (cpu.sf != cpu.of) { pc = 0x11015b9e; continue; }
  pc = 0x11015b97; continue;
 }
 0x11015b97 => {
  { let v: u32 = 0x4u32; cpu.edi = v; }
  pc = 0x11015baf; continue;
 }
 0x11015b9e => {
  { cpu.sub32(cpu.esi, 0x64u32); }
  if (cpu.sf != cpu.of) { pc = 0x11015baa; continue; }
  pc = 0x11015ba3; continue;
 }
 0x11015ba3 => {
  { let v: u32 = 0x3u32; cpu.edi = v; }
  pc = 0x11015baf; continue;
 }
 0x11015baa => {
  { let v: u32 = 0x2u32; cpu.edi = v; }
  pc = 0x11015baf; continue;
 }
 0x11015baf => {
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edi.wrapping_mul(1)), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edi.wrapping_mul(1)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x11015bdd; continue; }
  pc = 0x11015bbc; continue;
 }
 0x11015bbc => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0xau32; cpu.ecx = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u8 = (cpu.edx as u8).wrapping_add(0x30u8); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0xau32; cpu.ecx = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { cpu.poll(); pc = 0x11015bbc; continue; }
  pc = 0x11015bdd; continue;
 }
 0x11015bdd => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11015be4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11015be4); }
 let mut pc: u32 = 0x11015be4;
 loop { match pc {
 0x11015be4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  if cpu.zf { pc = 0x11015bf5; continue; }
  pc = 0x11015bf0; continue;
 }
 0x11015bf0 => {
  { let v: u32 = cpu.add32(cpu.eax, 0xcu32); cpu.eax = v; }
  pc = 0x11015bf8; continue;
 }
 0x11015bf5 => {
  { let v: u32 = cpu.add32(cpu.eax, 0x8u32); cpu.eax = v; }
  pc = 0x11015bf8; continue;
 }
 0x11015bf8 => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11015bfc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11015bfc); }
 let mut pc: u32 = 0x11015bfc;
 loop { match pc {
 0x11015bfc => {
  { let v: u32 = 0x11015964u32; cpu.w32(0x11027e20u32, v); }
  { let v: u32 = 0x11015be4u32; cpu.w32(0x11027e24u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11015c14(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11015c14); }
 let mut pc: u32 = 0x11015c14;
 loop { match pc {
 0x11015c14 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffbcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.ebp); cpu.edi = v; }
  { let v: u32 = 0x8000u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x13u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0x0u8; cpu.w8(0xfffffff7u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0x1u8; cpu.w8(0xfffffff6u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0x0u8; cpu.w8(0xfffffff5u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0x0u8; cpu.w8(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0x0u8; cpu.w8(0xfffffff3u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x11026d20u32); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = 0xfffffffeu32; cpu.esi = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0xffffffc3u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11015c6f; continue;
 }
 0x11015c6f => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(0x11015c79); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x11015c8b; continue; }
  pc = 0x11015c7f; continue;
 }
 0x11015c7f => {
  { let v: u32 = 0xffffffffu32; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11015f3e; continue;
 }
 0x11015c8b => {
  { cpu.and8((cpu.ebx as u8), 0x80u8); }
  if !cpu.zf { pc = 0x11015c99; continue; }
  pc = 0x11015c90; continue;
 }
 0x11015c90 => {
  { cpu.and8(cpu.r8(0x11027975u32.wrapping_add(cpu.ebx)), 0x1u8); }
  if !cpu.zf { cpu.poll(); pc = 0x11015c6f; continue; }
  pc = 0x11015c99; continue;
 }
 0x11015c99 => {
  { let v: u32 = cpu.dec32(cpu.r32(0x18u32.wrapping_add(cpu.ebp))); cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  if cpu.sf { pc = 0x11015db1; continue; }
  pc = 0x11015ca2; continue;
 }
 0x11015ca2 => {
  { cpu.sub32(cpu.ebx, 0x2bu32); }
  if !cpu.zf { pc = 0x11015cad; continue; }
  pc = 0x11015ca7; continue;
 }
 0x11015ca7 => {
  { let v: u8 = 0x1u8; cpu.w8(0xfffffff5u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11015cba; continue;
 }
 0x11015cad => {
  { cpu.sub32(cpu.ebx, 0x2du32); }
  if !cpu.zf { pc = 0x11015cd0; continue; }
  pc = 0x11015cb2; continue;
 }
 0x11015cb2 => {
  { let v: u8 = 0x1u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0xfffffff5u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0xfffffff7u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11015cba; continue;
 }
 0x11015cba => {
  { let v: u32 = cpu.dec32(cpu.r32(0x18u32.wrapping_add(cpu.ebp))); cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  if cpu.sf { pc = 0x11015db1; continue; }
  pc = 0x11015cc3; continue;
 }
 0x11015cc3 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(0x11015ccd); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x11015cd0; continue;
 }
 0x11015cd0 => {
  { cpu.sub8(cpu.r8(0xfffffff6u32.wrapping_add(cpu.ebp)), 0x1u8); }
  if !cpu.zf { pc = 0x11015cee; continue; }
  pc = 0x11015cd6; continue;
 }
 0x11015cd6 => {
  { cpu.sub8(cpu.r8(0xfffffff5u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x11015cee; continue; }
  pc = 0x11015cdc; continue;
 }
 0x11015cdc => {
  { cpu.sub32(cpu.ebx, 0x49u32); }
  if cpu.zf { pc = 0x11015f60; continue; }
  pc = 0x11015ce5; continue;
 }
 0x11015ce5 => {
  { cpu.sub32(cpu.ebx, 0x4eu32); }
  if cpu.zf { pc = 0x11015fd8; continue; }
  pc = 0x11015cee; continue;
 }
 0x11015cee => {
  { let v: u8 = 0x0u8; cpu.w8(0xfffffff6u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r8(0xffffffc3u32.wrapping_add(cpu.ebp)) as i8 as i32 as u32; cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if !cpu.zf { pc = 0x11015d16; continue; }
  pc = 0x11015cfa; continue;
 }
 0x11015cfa => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x8000u32); }
  if !cpu.zf { pc = 0x11015db6; continue; }
  pc = 0x11015d07; continue;
 }
 0x11015d07 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11015d0f; continue; }
  pc = 0x11015d0b; continue;
 }
 0x11015d0b => {
  { let v: u32 = cpu.esi; cpu.edx = v; }
  pc = 0x11015d11; continue;
 }
 0x11015d0f => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x11015d11; continue;
 }
 0x11015d11 => {
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x11015cba; continue;
 }
 0x11015d16 => {
  { cpu.sub32(cpu.ebx, 0x30u32); }
  if (cpu.sf != cpu.of) { pc = 0x11015db6; continue; }
  pc = 0x11015d1f; continue;
 }
 0x11015d1f => {
  { cpu.sub32(cpu.ebx, 0x39u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11015db6; continue; }
  pc = 0x11015d28; continue;
 }
 0x11015d28 => {
  { let v: u32 = cpu.ebx.wrapping_sub(0x30u32); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11015d5c; continue; }
  pc = 0x11015d30; continue;
 }
 0x11015d30 => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x0u32.wrapping_add(cpu.eax), v); }
  if cpu.zf { pc = 0x11015d44; continue; }
  pc = 0x11015d3a; continue;
 }
 0x11015d3a => {
  { let v: u32 = 0x1u32; cpu.esi = v; }
  cpu.poll(); pc = 0x11015cba; continue;
 }
 0x11015d44 => {
  { let v: u32 = cpu.esi | 0xffffffffu32; cpu.esi = v; }
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x8000u32); }
  if cpu.zf { cpu.poll(); pc = 0x11015cba; continue; }
  pc = 0x11015d54; continue;
 }
 0x11015d54 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x11015cba; continue;
 }
 0x11015d5c => {
  { cpu.sub32(cpu.esi, 0x9u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11015d71; continue; }
  pc = 0x11015d61; continue;
 }
 0x11015d61 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.eax); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(4)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  cpu.poll(); pc = 0x11015cba; continue;
 }
 0x11015d71 => {
  { cpu.sub32(cpu.esi, cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); }
  if (!cpu.zf && cpu.sf == cpu.of) { cpu.poll(); pc = 0x11015cba; continue; }
  pc = 0x11015d7a; continue;
 }
 0x11015d7a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = 0xffffffc4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffc4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffc8u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11015d8f); f_11014eac(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11015da1; continue; }
  pc = 0x11015d96; continue;
 }
 0x11015d96 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x11015cba; continue;
 }
 0x11015da1 => {
  { let v: u32 = cpu.r32(0xffffffc4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0xffffffc8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  cpu.poll(); pc = 0x11015cba; continue;
 }
 0x11015db1 => {
  { let v: u32 = 0x65u32; cpu.ebx = v; }
  pc = 0x11015db6; continue;
 }
 0x11015db6 => {
  { cpu.sub32(cpu.esi, 0xfffffffeu32); }
  if cpu.zf { pc = 0x11015f39; continue; }
  pc = 0x11015dbf; continue;
 }
 0x11015dbf => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x8000u32); }
  if !cpu.zf { pc = 0x11015dcb; continue; }
  pc = 0x11015dc8; continue;
 }
 0x11015dc8 => {
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11015dcb; continue;
 }
 0x11015dcb => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.ebx, 0x65u32); }
  if cpu.zf { pc = 0x11015dd7; continue; }
  pc = 0x11015dd2; continue;
 }
 0x11015dd2 => {
  { cpu.sub32(cpu.ebx, 0x45u32); }
  if !cpu.zf { pc = 0x11015e31; continue; }
  pc = 0x11015dd7; continue;
 }
 0x11015dd7 => {
  { let v: u32 = 0x1u32; cpu.w32(0xffffffbcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11015dde; continue;
 }
 0x11015dde => {
  { let v: u32 = cpu.dec32(cpu.r32(0x18u32.wrapping_add(cpu.ebp))); cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  if cpu.sf { pc = 0x11015e3f; continue; }
  pc = 0x11015de3; continue;
 }
 0x11015de3 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(0x11015ded); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11015e0b; continue; }
  pc = 0x11015df6; continue;
 }
 0x11015df6 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { cpu.sub32(cpu.ebx, 0x2du32); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffbcu32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x11015e06; continue; }
  pc = 0x11015e00; continue;
 }
 0x11015e00 => {
  { let v: u8 = 0x1u8; cpu.w8(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x11015dde; continue;
 }
 0x11015e06 => {
  { cpu.sub32(cpu.ebx, 0x2bu32); }
  if cpu.zf { cpu.poll(); pc = 0x11015dde; continue; }
  pc = 0x11015e0b; continue;
 }
 0x11015e0b => {
  { cpu.sub32(cpu.ebx, 0x30u32); }
  if (cpu.sf != cpu.of) { pc = 0x11015e31; continue; }
  pc = 0x11015e10; continue;
 }
 0x11015e10 => {
  { cpu.sub32(cpu.ebx, 0x39u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11015e31; continue; }
  pc = 0x11015e15; continue;
 }
 0x11015e15 => {
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.edx); cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0xffffffd0u32); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.edi = v; }
  { cpu.sub32(cpu.ebx, 0x1344u32); }
  if (cpu.zf || cpu.sf != cpu.of) { cpu.poll(); pc = 0x11015dde; continue; }
  pc = 0x11015e2b; continue;
 }
 0x11015e2b => {
  { let v: u8 = 0x1u8; cpu.w8(0xfffffff3u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x11015dde; continue;
 }
 0x11015e31 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(0x11015e39); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11015e3f; continue;
 }
 0x11015e3f => {
  { cpu.sub8(cpu.r8(0xfffffff4u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x11015e4a; continue; }
  pc = 0x11015e45; continue;
 }
 0x11015e45 => {
  { let v: u32 = cpu.neg32(cpu.edi); cpu.edi = v; }
  { let v: u8 = cpu.neg8(cpu.r8(0xfffffff3u32.wrapping_add(cpu.ebp))); cpu.w8(0xfffffff3u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11015e4a; continue;
 }
 0x11015e4a => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf == cpu.of) { pc = 0x11015e5f; continue; }
  pc = 0x11015e4e; continue;
 }
 0x11015e4e => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11015f00; continue;
 }
 0x11015e5f => {
  { cpu.sub8(cpu.r8(0xfffffff3u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x11015eaa; continue; }
  pc = 0x11015e65; continue;
 }
 0x11015e65 => {
  { cpu.sub8(cpu.r8(0xfffffff3u32.wrapping_add(cpu.ebp)), 0x1u8); }
  if !cpu.zf { pc = 0x11015e95; continue; }
  pc = 0x11015e6b; continue;
 }
 0x11015e6b => {
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u16 = 0xffffu16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x6u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x2u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u16 = 0x7ffeu16; cpu.w16(0x8u32.wrapping_add(cpu.ecx), v); }
  pc = 0x11015ea1; continue;
 }
 0x11015e95 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11015ea1; continue;
 }
 0x11015ea1 => {
  { let v: u32 = 0x2u32; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11015f00; continue;
 }
 0x11015eaa => {
  { cpu.sub32(cpu.esi, cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11015eb4; continue; }
  pc = 0x11015eaf; continue;
 }
 0x11015eaf => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  pc = 0x11015eb6; continue;
 }
 0x11015eb4 => {
  { let v: u32 = cpu.esi; cpu.edx = v; }
  pc = 0x11015eb6; continue;
 }
 0x11015eb6 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi.wrapping_add(cpu.eax); cpu.edi = v; }
  cpu.push(0x11015ec6); f_1101459c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf80(0xffffffdcu32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x11015f00; continue; }
  pc = 0x11015ece; continue;
 }
 0x11015ece => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11015ed6; continue; }
  pc = 0x11015ed2; continue;
 }
 0x11015ed2 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x11015eda; continue;
 }
 0x11015ed6 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  pc = 0x11015eda; continue;
 }
 0x11015eda => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11015ee0); f_11016788(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf80(0xffffffd0u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.sf == cpu.of) { pc = 0x11015ef5; continue; }
  pc = 0x11015ee8; continue;
 }
 0x11015ee8 => {
  { let v = cpu.rf80(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.rf80(0xffffffd0u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(1) / cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0xffffffdcu32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  pc = 0x11015f00; continue;
 }
 0x11015ef5 => {
  { let v = cpu.rf80(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.rf80(0xffffffd0u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(1) * cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0xffffffdcu32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  pc = 0x11015f00; continue;
 }
 0x11015f00 => {
  { cpu.sub8(cpu.r8(0xfffffff7u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x11015f0e; continue; }
  pc = 0x11015f06; continue;
 }
 0x11015f06 => {
  { let v = cpu.rf80(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf80(0xffffffdcu32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  pc = 0x11015f0e; continue;
 }
 0x11015f0e => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.edx)), cpu.ecx); cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u16 = cpu.r16(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x8u32.wrapping_add(cpu.ecx), v); }
  pc = 0x11016060; continue;
 }
 0x11015f39 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11015f3e; continue;
 }
 0x11015f3e => {
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.sf != cpu.of) { pc = 0x11015f52; continue; }
  pc = 0x11015f44; continue;
 }
 0x11015f44 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(0x11015f4c); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11015f52; continue;
 }
 0x11015f52 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x11015f00; continue;
 }
 0x11015f60 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(0x11015f6a); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0x18u32.wrapping_add(cpu.ebp))); cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  if cpu.sf { cpu.poll(); pc = 0x11015f39; continue; }
  pc = 0x11015f72; continue;
 }
 0x11015f72 => {
  { cpu.sub32(cpu.ebx, 0x4eu32); }
  if !cpu.zf { cpu.poll(); pc = 0x11015f39; continue; }
  pc = 0x11015f77; continue;
 }
 0x11015f77 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(0x11015f81); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0x18u32.wrapping_add(cpu.ebp))); cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  if cpu.sf { cpu.poll(); pc = 0x11015f39; continue; }
  pc = 0x11015f89; continue;
 }
 0x11015f89 => {
  { cpu.sub32(cpu.ebx, 0x46u32); }
  if !cpu.zf { cpu.poll(); pc = 0x11015f39; continue; }
  pc = 0x11015f8e; continue;
 }
 0x11015f8e => {
  { cpu.sub8(cpu.r8(0xfffffff7u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x11015fb6; continue; }
  pc = 0x11015f94; continue;
 }
 0x11015f94 => {
  { let v: u32 = cpu.r32(0x11027f2au32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x11027f2eu32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = cpu.r16(0x11027f32u32); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x11015f0e; continue;
 }
 0x11015fb6 => {
  { let v: u32 = cpu.r32(0x11027f20u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x11027f24u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = cpu.r16(0x11027f28u32); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x11015f0e; continue;
 }
 0x11015fd8 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(0x11015fe2); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0x18u32.wrapping_add(cpu.ebp))); cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  if cpu.sf { cpu.poll(); pc = 0x11015f39; continue; }
  pc = 0x11015fee; continue;
 }
 0x11015fee => {
  { cpu.sub32(cpu.ebx, 0x41u32); }
  if !cpu.zf { cpu.poll(); pc = 0x11015f39; continue; }
  pc = 0x11015ff7; continue;
 }
 0x11015ff7 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(0x11016001); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0x18u32.wrapping_add(cpu.ebp))); cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  if cpu.sf { cpu.poll(); pc = 0x11015f39; continue; }
  pc = 0x1101600d; continue;
 }
 0x1101600d => {
  { cpu.sub32(cpu.ebx, 0x4eu32); }
  if !cpu.zf { cpu.poll(); pc = 0x11015f39; continue; }
  pc = 0x11016016; continue;
 }
 0x11016016 => {
  { cpu.sub8(cpu.r8(0xfffffff7u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x1101603e; continue; }
  pc = 0x1101601c; continue;
 }
 0x1101601c => {
  { let v: u32 = cpu.r32(0x11027f3eu32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x11027f42u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = cpu.r16(0x11027f46u32); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x11015f0e; continue;
 }
 0x1101603e => {
  { let v: u32 = cpu.r32(0x11027f34u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x11027f38u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = cpu.r16(0x11027f3cu32); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x11015f0e; continue;
 }
 0x11016060 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11016068(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11016068); }
 let mut pc: u32 = 0x11016068;
 loop { match pc {
 0x11016068 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.and8((cpu.eax as u8), 0x4u8); }
  if cpu.zf { pc = 0x1101609e; continue; }
  pc = 0x1101607a; continue;
 }
 0x1101607a => {
  { let v = cpu.r32(0x11027e94u32); cpu.push(v); }
  { let v = cpu.r32(0x11027e90u32); cpu.push(v); }
  { let v: u16 = cpu.r16(0x8u32.wrapping_add(cpu.ebx)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x11016097); f_11015614(cpu);
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  pc = 0x110160d8; continue;
 }
 0x1101609e => {
  { cpu.and8((cpu.eax as u8), 0x8u8); }
  if cpu.zf { pc = 0x110160b6; continue; }
  pc = 0x110160a2; continue;
 }
 0x110160a2 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x8u32.wrapping_add(cpu.ebx)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x110160d8; continue;
 }
 0x110160b6 => {
  { let v = cpu.rf80(0x11027f20u32); cpu.fpush(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u16 = cpu.r16(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x110160d3); f_11015614(cpu);
  { let v = cpu.st(0); cpu.wf32(0x0u32.wrapping_add(cpu.esi), v); cpu.fpop(); }
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  pc = 0x110160d8; continue;
 }
 0x110160d8 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110160dc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110160dc); }
 let mut pc: u32 = 0x110160dc;
 loop { match pc {
 0x110160dc => {
  { let v: u32 = 0x11015c14u32; cpu.w32(0x11027e28u32, v); }
  { let v: u32 = 0x11016068u32; cpu.w32(0x11027e2cu32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110160f4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110160f4); }
 let mut pc: u32 = 0x110160f4;
 loop { match pc {
 0x110160f4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.eax))); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edx)) as i8 as i32 as u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1101610a; continue; }
  pc = 0x11016105; continue;
 }
 0x11016105 => {
  { let v: u32 = cpu.or32(cpu.edx, 0xffffffffu32); cpu.edx = v; }
  pc = 0x1101610c; continue;
 }
 0x1101610a => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  pc = 0x1101610c; continue;
 }
 0x1101610c => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11016110(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11016110); }
 let mut pc: u32 = 0x11016110;
 loop { match pc {
 0x11016110 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0x0u32.wrapping_add(cpu.eax))); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1101611c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1101611c); }
 let mut pc: u32 = 0x1101611c;
 loop { match pc {
 0x1101611c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffecu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = 0x7fffu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x11016110u32; cpu.push(v); }
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = 0x110160f4u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1101614f); f_11013ff4(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11016160; continue; }
  pc = 0x11016158; continue;
 }
 0x11016158 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_sub(cpu.ecx); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11016170; continue;
 }
 0x11016160 => {
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 0x2u32); }
  if !cpu.zf { pc = 0x11016170; continue; }
  pc = 0x11016166; continue;
 }
 0x11016166 => {
  { let v: u32 = 0x22u32; cpu.w32(0x11028340u32, v); }
  pc = 0x11016170; continue;
 }
 0x11016170 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x11016179; continue; }
  pc = 0x11016174; continue;
 }
 0x11016174 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x11016179; continue;
 }
 0x11016179 => {
  { let v = cpu.rf80(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11016184(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11016184); }
 let mut pc: u32 = 0x11016184;
 loop { match pc {
 0x11016184 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.r32(0x11027e94u32); cpu.push(v); }
  { let v = cpu.r32(0x11027e90u32); cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110161a0); f_1101611c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff4u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x110161b0); f_11015614(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110161b8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110161b8); }
 let mut pc: u32 = 0x110161b8;
 loop { match pc {
 0x110161b8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.eax))); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edx)) as i8 as i32 as u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110161ce; continue; }
  pc = 0x110161c9; continue;
 }
 0x110161c9 => {
  { let v: u32 = cpu.or32(cpu.edx, 0xffffffffu32); cpu.edx = v; }
  pc = 0x110161d0; continue;
 }
 0x110161ce => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  pc = 0x110161d0; continue;
 }
 0x110161d0 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110161d4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110161d4); }
 let mut pc: u32 = 0x110161d4;
 loop { match pc {
 0x110161d4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0x0u32.wrapping_add(cpu.eax))); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110161e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110161e0); }
 let mut pc: u32 = 0x110161e0;
 loop { match pc {
 0x110161e0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x11028340u32, v); }
  pc = 0x11016200; continue;
 }
 0x110161fa => {
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11016200; continue;
 }
 0x11016200 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)) as i8 as i32 as u32; cpu.eax = v; }
  { cpu.and8(cpu.r8(0x11027975u32.wrapping_add(cpu.eax)), 0x1u8); }
  if !cpu.zf { cpu.poll(); pc = 0x110161fa; continue; }
  pc = 0x1101620f; continue;
 }
 0x1101620f => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edx)), 0x2du8); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x7fffu32; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u8 = (cpu.zf) as u8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x110161d4u32; cpu.push(v); }
  { let v = 0x110161b8u32; cpu.push(v); }
  { let v: u32 = cpu.ebx & 0x1u32; cpu.ebx = v; }
  cpu.push(0x1101623f); f_1100752c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11016250; continue; }
  pc = 0x11016248; continue;
 }
 0x11016248 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_sub(cpu.edx); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1101628c; continue;
 }
 0x11016250 => {
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 0x2u32); }
  if !cpu.zf { pc = 0x11016262; continue; }
  pc = 0x11016256; continue;
 }
 0x11016256 => {
  { let v: u32 = 0x22u32; cpu.w32(0x11028340u32, v); }
  pc = 0x1101628c; continue;
 }
 0x11016262 => {
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 0x1u32); }
  if !cpu.zf { pc = 0x1101628c; continue; }
  pc = 0x11016268; continue;
 }
 0x11016268 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = ((cpu.sf == cpu.of)) as u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx & 0x1u32; cpu.ecx = v; }
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  if !cpu.zf { pc = 0x1101628c; continue; }
  pc = 0x11016274; continue;
 }
 0x11016274 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1101628c; continue; }
  pc = 0x11016278; continue;
 }
 0x11016278 => {
  { let v: u32 = 0x22u32; cpu.w32(0x11028340u32, v); }
  { let v: u32 = 0x80000000u32; cpu.eax = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x1101628c; continue; }
  pc = 0x1101628b; continue;
 }
 0x1101628b => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  pc = 0x1101628c; continue;
 }
 0x1101628c => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11016295; continue; }
  pc = 0x11016290; continue;
 }
 0x11016290 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x11016295; continue;
 }
 0x11016295 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1101629c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1101629c); }
 let mut pc: u32 = 0x1101629c;
 loop { match pc {
 0x1101629c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.eax))); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edx)) as i8 as i32 as u32; cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110162b2; continue; }
  pc = 0x110162ad; continue;
 }
 0x110162ad => {
  { let v: u32 = cpu.or32(cpu.edx, 0xffffffffu32); cpu.edx = v; }
  pc = 0x110162b4; continue;
 }
 0x110162b2 => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  pc = 0x110162b4; continue;
 }
 0x110162b4 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110162b8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110162b8); }
 let mut pc: u32 = 0x110162b8;
 loop { match pc {
 0x110162b8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0x0u32.wrapping_add(cpu.eax))); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110162c4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110162c4); }
 let mut pc: u32 = 0x110162c4;
 loop { match pc {
 0x110162c4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110162e0; continue;
 }
 0x110162da => {
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x110162e0; continue;
 }
 0x110162e0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)) as i8 as i32 as u32; cpu.eax = v; }
  { cpu.and8(cpu.r8(0x11027975u32.wrapping_add(cpu.eax)), 0x1u8); }
  if !cpu.zf { cpu.poll(); pc = 0x110162da; continue; }
  pc = 0x110162ef; continue;
 }
 0x110162ef => {
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v = 0x7fffu32; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0x11028340u32, v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x110162b8u32; cpu.push(v); }
  { let v = 0x1101629cu32; cpu.push(v); }
  cpu.push(0x1101631b); f_1100752c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1101632c; continue; }
  pc = 0x11016324; continue;
 }
 0x11016324 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_sub(cpu.edx); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1101633f; continue;
 }
 0x1101632c => {
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 0x2u32); }
  if !cpu.zf { pc = 0x1101633f; continue; }
  pc = 0x11016332; continue;
 }
 0x11016332 => {
  { let v: u32 = cpu.eax | 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = 0x22u32; cpu.w32(0x11028340u32, v); }
  pc = 0x1101633f; continue;
 }
 0x1101633f => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x11016348; continue; }
  pc = 0x11016343; continue;
 }
 0x11016343 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x11016348; continue;
 }
 0x11016348 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11016350(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11016350); }
 let mut pc: u32 = 0x11016350;
 loop { match pc {
 0x11016350 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffd8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u16 = 0xau16; cpu.w16(0xfffffffeu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x2u32); cpu.eax = v; }
  if cpu.zf { pc = 0x11016373; continue; }
  pc = 0x11016367; continue;
 }
 0x11016367 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x4u32); cpu.eax = v; }
  if cpu.zf { pc = 0x1101637d; continue; }
  pc = 0x1101636c; continue;
 }
 0x1101636c => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x2u32); cpu.eax = v; }
  if cpu.zf { pc = 0x11016387; continue; }
  pc = 0x11016371; continue;
 }
 0x11016371 => {
  pc = 0x1101639d; continue;
 }
 0x11016373 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.rf32(0x0u32.wrapping_add(cpu.edx)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  pc = 0x1101639d; continue;
 }
 0x1101637d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.ecx)); cpu.fpush(v); }
  { let v = cpu.st(0); cpu.wf80(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  pc = 0x1101639d; continue;
 }
 0x11016387 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = cpu.r16(0x8u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1101639d; continue;
 }
 0x1101639d => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = cpu.r16(0x8u32.wrapping_add(cpu.eax)); cpu.ebx = (cpu.ebx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u16 = (cpu.edx as u16) & 0x7fffu16; cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x8u32.wrapping_add(cpu.eax), v); }
  { cpu.and8(((cpu.ebx >> 8) as u8), 0x80u8); }
  { let v: u8 = (!cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110163cc); f_110145f0(cpu);
  { let v: u16 = (cpu.eax as u16) & 0x4700u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub16((cpu.eax as u16), 0x4000u16); }
  if !cpu.zf { pc = 0x11016412; continue; }
  pc = 0x110163d7; continue;
 }
 0x110163d7 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x110163e1; continue; }
  pc = 0x110163de; continue;
 }
 0x110163de => {
  { let v: u32 = cpu.neg32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x110163e1; continue;
 }
 0x110163e1 => {
  { cpu.sub32(cpu.ebx, 0x28u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110163eb; continue; }
  pc = 0x110163e6; continue;
 }
 0x110163e6 => {
  { let v: u32 = 0x28u32; cpu.ebx = v; }
  pc = 0x110163eb; continue;
 }
 0x110163eb => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x30u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110163f7); f_11002b9c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ebx.wrapping_mul(1)), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x1101661a; continue;
 }
 0x11016412 => {
  { cpu.sub16((cpu.eax as u16), 0x500u16); }
  if !cpu.zf { pc = 0x11016422; continue; }
  pc = 0x11016418; continue;
 }
 0x11016418 => {
  { let v: u32 = 0x7fffu32; cpu.eax = v; }
  pc = 0x1101661a; continue;
 }
 0x11016422 => {
  { cpu.sub16((cpu.eax as u16), 0x100u16); }
  if !cpu.zf { pc = 0x11016432; continue; }
  pc = 0x11016428; continue;
 }
 0x11016428 => {
  { let v: u32 = 0x7ffeu32; cpu.eax = v; }
  pc = 0x1101661a; continue;
 }
 0x11016432 => {
  { let v: u32 = (cpu.ebx as u16) as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x7fffu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xffffc001u32); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, 0x4d10u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x7u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx & 0xffu32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.edx & 0xffffu32; cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 16u32); cpu.ecx = v; }
  { cpu.and32(cpu.eax, 0xffffu32); }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x1101647f; continue; }
  pc = 0x1101647c; continue;
 }
 0x1101647c => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1101647f; continue;
 }
 0x1101647f => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11016494; continue; }
  pc = 0x11016486; continue;
 }
 0x11016486 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x110163d7; continue; }
  pc = 0x11016494; continue;
 }
 0x11016494 => {
  { cpu.sub32(cpu.edi, 0x13u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1101649e; continue; }
  pc = 0x11016499; continue;
 }
 0x11016499 => {
  { let v: u32 = 0x13u32; cpu.edi = v; }
  pc = 0x1101649e; continue;
 }
 0x1101649e => {
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp))); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110164ec; continue; }
  pc = 0x110164a7; continue;
 }
 0x110164a7 => {
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf == cpu.of) { pc = 0x110164b1; continue; }
  pc = 0x110164ad; continue;
 }
 0x110164ad => {
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  { let v: u32 = cpu.neg32(cpu.ebx); cpu.ebx = v; }
  pc = 0x110164b1; continue;
 }
 0x110164b1 => {
  { cpu.sub32(cpu.ebx, 0x1344u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110164be; continue; }
  pc = 0x110164b9; continue;
 }
 0x110164b9 => {
  { let v: u32 = 0x1344u32; cpu.ebx = v; }
  pc = 0x110164be; continue;
 }
 0x110164be => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110164c4); f_11016788(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf80(0xffffffe0u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf == cpu.of) { pc = 0x110164db; continue; }
  pc = 0x110164cc; continue;
 }
 0x110164cc => {
  { let v = cpu.rf80(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.rf80(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0) / cpu.st(1); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.esi.wrapping_add(cpu.ebx); cpu.esi = v; }
  pc = 0x110164e8; continue;
 }
 0x110164db => {
  { let v = cpu.rf80(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.rf80(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(1) * cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.ebx); cpu.esi = v; }
  { let v = cpu.st(0); cpu.wf80(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  pc = 0x110164e8; continue;
 }
 0x110164e8 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { cpu.poll(); pc = 0x110164a7; continue; }
  pc = 0x110164ec; continue;
 }
 0x110164ec => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110164f2); f_11016788(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf80(0xffffffe0u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf80(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.rf80(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b); cpu.fpop(); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.cf { pc = 0x11016527; continue; }
  pc = 0x11016503; continue;
 }
 0x11016503 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.edi, 0x13u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1101655e; continue; }
  pc = 0x1101650c; continue;
 }
 0x1101650c => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1101655e; continue; }
  pc = 0x11016512; continue;
 }
 0x11016512 => {
  { let v: u32 = cpu.r16(0xfffffffeu32.wrapping_add(cpu.ebp)) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v = (cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.rf80(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0) / cpu.st(1); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  pc = 0x1101655e; continue;
 }
 0x11016527 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.edi); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11016530); f_11016788(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf80(0xffffffe0u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf80(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.rf80(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.fcom(a, b); cpu.fpop(); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if (cpu.cf || cpu.zf) { pc = 0x1101655e; continue; }
  pc = 0x11016541; continue;
 }
 0x11016541 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1101655e; continue; }
  pc = 0x1101654b; continue;
 }
 0x1101654b => {
  { let v: u32 = cpu.r16(0xfffffffeu32.wrapping_add(cpu.ebp)) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v = (cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)) as i32 as f64); cpu.fpush(v); }
  { let v = cpu.rf80(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(1) * cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  pc = 0x1101655e; continue;
 }
 0x1101655e => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x110163d7; continue; }
  pc = 0x11016566; continue;
 }
 0x11016566 => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11016573); f_110145cc(cpu);
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edi); cpu.edx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x110165a4; continue; }
  pc = 0x1101658a; continue;
 }
 0x1101658a => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0xffu32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = cpu.esi ^ 0x1u32; cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { cpu.poll(); pc = 0x110163d7; continue; }
  pc = 0x110165a2; continue;
 }
 0x110165a2 => {
  pc = 0x110165be; continue;
 }
 0x110165a4 => {
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110165ad); f_11014e84(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = (cpu.eax as u8) as i8 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.esi | cpu.edx; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x30u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  if cpu.zf { pc = 0x110165be; continue; }
  pc = 0x110165bc; continue;
 }
 0x110165bc => {
  cpu.poll(); pc = 0x110165a4; continue;
 }
 0x110165be => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x110165d8; continue; }
  pc = 0x110165c2; continue;
 }
 0x110165c2 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x110165d1; continue; }
  pc = 0x110165cb; continue;
 }
 0x110165cb => {
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = 0x30u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x110165d1; continue;
 }
 0x110165d1 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0x31u8; cpu.w8(0x1u32.wrapping_add(cpu.ebx), v); }
  pc = 0x110165d8; continue;
 }
 0x110165d8 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x110165e5; continue; }
  pc = 0x110165df; continue;
 }
 0x110165df => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.ebx = v; }
  pc = 0x110165e5; continue;
 }
 0x110165e5 => {
  { cpu.sub32(cpu.ebx, 0x28u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110165ef; continue; }
  pc = 0x110165ea; continue;
 }
 0x110165ea => {
  { let v: u32 = 0x28u32; cpu.ebx = v; }
  pc = 0x110165ef; continue;
 }
 0x110165ef => {
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.r32(0x14u32.wrapping_add(cpu.ebp))); cpu.edx = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.edx); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11016617; continue; }
  pc = 0x11016601; continue;
 }
 0x11016601 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x30u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1101660d); f_11002b9c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(1)), v); }
  pc = 0x11016617; continue;
 }
 0x11016617 => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x1101661a; continue;
 }
 0x1101661a => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11016624(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11016624); }
 let mut pc: u32 = 0x11016624;
 loop { match pc {
 0x11016624 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffff88u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1101664a; continue; }
  pc = 0x11016642; continue;
 }
 0x11016642 => {
  { let v = cpu.rf80(0x110166d0u32); cpu.fpush(v); }
  pc = 0x1101664c; continue;
 }
 0x1101664a => {
  { let v = cpu.rf80(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  pc = 0x1101664c; continue;
 }
 0x1101664c => {
  { let v = cpu.st(0); cpu.wf80(0xffffffe0u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x1101665b; continue; }
  pc = 0x11016653; continue;
 }
 0x11016653 => {
  { let v = cpu.rf80(0x110166d0u32); cpu.fpush(v); }
  pc = 0x1101665d; continue;
 }
 0x1101665b => {
  { let v = cpu.rf80(0x0u32.wrapping_add(cpu.edx)); cpu.fpush(v); }
  pc = 0x1101665d; continue;
 }
 0x1101665d => {
  { let v = cpu.st(0); cpu.wf80(0xffffffeau32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xffffffd8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = cpu.r16(0x20u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x11027ebcu32); cpu.push(0x1101667e); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110166c7; continue; }
  pc = 0x11016683; continue;
 }
 0x11016683 => {
  { let v: u32 = cpu.r32(0x11027ebcu32.wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x11027f48u32; cpu.push(v); }
  { let v: u32 = 0xffffff88u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1101669a); f_11007a94(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0xfffffffeu32); cpu.ebx = v; }
  { let v: u32 = cpu.sub32(cpu.ebx, 0x3u32); cpu.ebx = v; }
  if cpu.cf { pc = 0x110166a7; continue; }
  pc = 0x110166a5; continue;
 }
 0x110166a5 => {
  pc = 0x110166b3; continue;
 }
 0x110166a7 => {
  { let v: u32 = 0x22u32; cpu.w32(0x11028340u32, v); }
  pc = 0x110166bd; continue;
 }
 0x110166b3 => {
  { let v: u32 = 0x21u32; cpu.w32(0x11028340u32, v); }
  pc = 0x110166bd; continue;
 }
 0x110166bd => {
  { let v: u32 = 0xffffff88u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110166c6); f_11019c88(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x110166c7; continue;
 }
 0x110166c7 => {
  { let v = cpu.rf80(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110166d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110166d0); }
 let mut pc: u32 = 0x110166d0;
 loop { match pc {
 0x110166d0 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  f_110166dc(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110166dc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110166dc); }
 let mut pc: u32 = 0x110166dc;
 loop { match pc {
 0x110166dc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffff90u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11016702; continue; }
  pc = 0x110166fa; continue;
 }
 0x110166fa => {
  { let v = cpu.rf64(0x11016780u32); cpu.fpush(v); }
  pc = 0x11016704; continue;
 }
 0x11016702 => {
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  pc = 0x11016704; continue;
 }
 0x11016704 => {
  { let v = cpu.st(0); cpu.wf64(0xffffffe8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x11016713; continue; }
  pc = 0x1101670b; continue;
 }
 0x1101670b => {
  { let v = cpu.rf64(0x11016780u32); cpu.fpush(v); }
  pc = 0x11016715; continue;
 }
 0x11016713 => {
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.edx)); cpu.fpush(v); }
  pc = 0x11016715; continue;
 }
 0x11016715 => {
  { let v = cpu.st(0); cpu.wf64(0xfffffff0u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x11027eb8u32); cpu.push(0x1101672e); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11016777; continue; }
  pc = 0x11016733; continue;
 }
 0x11016733 => {
  { let v: u32 = cpu.r32(0x11027ebcu32.wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x11027f58u32; cpu.push(v); }
  { let v: u32 = 0xffffff90u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1101674a); f_11007a94(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0xfffffffeu32); cpu.ebx = v; }
  { let v: u32 = cpu.sub32(cpu.ebx, 0x3u32); cpu.ebx = v; }
  if cpu.cf { pc = 0x11016757; continue; }
  pc = 0x11016755; continue;
 }
 0x11016755 => {
  pc = 0x11016763; continue;
 }
 0x11016757 => {
  { let v: u32 = 0x22u32; cpu.w32(0x11028340u32, v); }
  pc = 0x1101676d; continue;
 }
 0x11016763 => {
  { let v: u32 = 0x21u32; cpu.w32(0x11028340u32, v); }
  pc = 0x1101676d; continue;
 }
 0x1101676d => {
  { let v: u32 = 0xffffff90u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11016776); f_11019c88(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11016777; continue;
 }
 0x11016777 => {
  { let v = cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11016780(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11016780); }
 let mut pc: u32 = 0x11016780;
 loop { match pc {
 0x11016780 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  f_11016788(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11016788(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11016788); }
 let mut pc: u32 = 0x11016788;
 loop { match pc {
 0x11016788 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0xffffecbcu32); }
  if (cpu.sf == cpu.of) { pc = 0x110167a5; continue; }
  pc = 0x1101679a; continue;
 }
 0x1101679a => {
  { let v = cpu.rf80(0x110168e4u32); cpu.fpush(v); }
  pc = 0x110168dc; continue;
 }
 0x110167a5 => {
  { cpu.sub32(cpu.edx, 0x1344u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110167b8; continue; }
  pc = 0x110167ad; continue;
 }
 0x110167ad => {
  { let v = cpu.rf80(0x1102801eu32); cpu.fpush(v); }
  pc = 0x110168dc; continue;
 }
 0x110167b8 => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x110167c7; continue; }
  pc = 0x110167bc; continue;
 }
 0x110167bc => {
  { let v = cpu.rf80(0x110168f0u32); cpu.fpush(v); }
  pc = 0x110168dc; continue;
 }
 0x110167c7 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if (cpu.sf == cpu.of) { pc = 0x110167d1; continue; }
  pc = 0x110167cd; continue;
 }
 0x110167cd => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  pc = 0x110167d1; continue;
 }
 0x110167d1 => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x7u32; cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 3u32); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11027f68u32.wrapping_add(cpu.ecx.wrapping_mul(2))); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x11027f6cu32.wrapping_add(cpu.ecx.wrapping_mul(2))); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = cpu.r16(0x11027f70u32.wrapping_add(cpu.ecx.wrapping_mul(2))); cpu.ebx = (cpu.ebx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x1101680e; continue; }
  pc = 0x11016800; continue;
 }
 0x11016800 => {
  { let v = cpu.rf80(0x11027fb8u32); cpu.fpush(v); }
  { let v = cpu.rf80(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(1) * cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  pc = 0x1101680e; continue;
 }
 0x1101680e => {
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110168ca; continue; }
  pc = 0x11016818; continue;
 }
 0x11016818 => {
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  if cpu.zf { pc = 0x1101682a; continue; }
  pc = 0x1101681c; continue;
 }
 0x1101681c => {
  { let v = cpu.rf80(0x11027fc4u32); cpu.fpush(v); }
  { let v = cpu.rf80(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(1) * cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  pc = 0x1101682a; continue;
 }
 0x1101682a => {
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  if cpu.zf { pc = 0x1101683e; continue; }
  pc = 0x11016830; continue;
 }
 0x11016830 => {
  { let v = cpu.rf80(0x11027fceu32); cpu.fpush(v); }
  { let v = cpu.rf80(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(1) * cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  pc = 0x1101683e; continue;
 }
 0x1101683e => {
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  if cpu.zf { pc = 0x11016852; continue; }
  pc = 0x11016844; continue;
 }
 0x11016844 => {
  { let v = cpu.rf80(0x11027fd8u32); cpu.fpush(v); }
  { let v = cpu.rf80(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(1) * cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  pc = 0x11016852; continue;
 }
 0x11016852 => {
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  if cpu.zf { pc = 0x11016866; continue; }
  pc = 0x11016858; continue;
 }
 0x11016858 => {
  { let v = cpu.rf80(0x11027fe2u32); cpu.fpush(v); }
  { let v = cpu.rf80(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(1) * cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  pc = 0x11016866; continue;
 }
 0x11016866 => {
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  if cpu.zf { pc = 0x1101687a; continue; }
  pc = 0x1101686c; continue;
 }
 0x1101686c => {
  { let v = cpu.rf80(0x11027fecu32); cpu.fpush(v); }
  { let v = cpu.rf80(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(1) * cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  pc = 0x1101687a; continue;
 }
 0x1101687a => {
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  if cpu.zf { pc = 0x1101688e; continue; }
  pc = 0x11016880; continue;
 }
 0x11016880 => {
  { let v = cpu.rf80(0x11027ff6u32); cpu.fpush(v); }
  { let v = cpu.rf80(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(1) * cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  pc = 0x1101688e; continue;
 }
 0x1101688e => {
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  if cpu.zf { pc = 0x110168a2; continue; }
  pc = 0x11016894; continue;
 }
 0x11016894 => {
  { let v = cpu.rf80(0x11028000u32); cpu.fpush(v); }
  { let v = cpu.rf80(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(1) * cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  pc = 0x110168a2; continue;
 }
 0x110168a2 => {
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  if cpu.zf { pc = 0x110168b6; continue; }
  pc = 0x110168a8; continue;
 }
 0x110168a8 => {
  { let v = cpu.rf80(0x1102800au32); cpu.fpush(v); }
  { let v = cpu.rf80(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(1) * cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  pc = 0x110168b6; continue;
 }
 0x110168b6 => {
  { let v: u32 = cpu.sar32(cpu.eax, 1u32); cpu.eax = v; }
  { cpu.and8((cpu.eax as u8), 0x1u8); }
  if cpu.zf { pc = 0x110168ca; continue; }
  pc = 0x110168bc; continue;
 }
 0x110168bc => {
  { let v = cpu.rf80(0x11028014u32); cpu.fpush(v); }
  { let v = cpu.rf80(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(1) * cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf80(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  pc = 0x110168ca; continue;
 }
 0x110168ca => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if (cpu.sf == cpu.of) { pc = 0x110168d9; continue; }
  pc = 0x110168ce; continue;
 }
 0x110168ce => {
  { let v = cpu.rf80(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.rf32(0x110168fcu32) / cpu.st(0); cpu.set_st(0, v); }
  pc = 0x110168dc; continue;
 }
 0x110168d9 => {
  { let v = cpu.rf80(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  pc = 0x110168dc; continue;
 }
 0x110168dc => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110168e4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110168e4); }
 let mut pc: u32 = 0x110168e4;
 loop { match pc {
 0x110168e4 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x3fffu32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x3fffu32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), 0x55u8); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1101690d); f_11015388(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff4u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1101691d); f_1100ed50(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11016900(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11016900); }
 let mut pc: u32 = 0x11016900;
 loop { match pc {
 0x11016900 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1101690d); f_11015388(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff4u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf80(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1101691d); f_1100ed50(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11016924(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11016924); }
 let mut pc: u32 = 0x11016924;
 loop { match pc {
 0x11016924 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffdcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11016938); f_1100d2f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x1388u32; cpu.push(v); }
  { let v: u16 = cpu.r16(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11016968); f_110153e8(cpu);
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11016988(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11016988); }
 let mut pc: u32 = 0x11016988;
 loop { match pc {
 0x11016988 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x0u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x8u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x110169a5); f_110150f0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110169ac(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110169ac); }
 let mut pc: u32 = 0x110169ac;
 loop { match pc {
 0x110169ac => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x0u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x8u32.wrapping_add(cpu.eax)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110169c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110169c0); }
 let mut pc: u32 = 0x110169c0;
 loop { match pc {
 0x110169c0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xfffffff0u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x0u32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x8u32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x0u32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x8u32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff0u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11016a08(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11016a08); }
 let mut pc: u32 = 0x11016a08;
 loop { match pc {
 0x11016a08 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xffffffe0u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x0u32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x8u32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v = cpu.st(1) - cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x0u32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.eax)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x8u32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff0u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11016a6c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11016a6c); }
 let mut pc: u32 = 0x11016a6c;
 loop { match pc {
 0x11016a6c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffd4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11016a81); f_110169ac(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v = cpu.st(0); cpu.wf80(0xfffffff4u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf64(0xffffffecu32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffd4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11016abc); f_110169c0(cpu);
  { let v = cpu.rf80(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.ebx)) / cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.ebx), v); cpu.fpop(); }
  { let v = cpu.rf80(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebx)) / cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf64(0x8u32.wrapping_add(cpu.ebx), v); cpu.fpop(); }
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11016ad8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11016ad8); }
 let mut pc: u32 = 0x11016ad8;
 loop { match pc {
 0x11016ad8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffb8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11016aed); f_110169ac(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff0u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffb8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffb8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffbcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffc0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffc4u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0xffffffc8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11016b30); f_11016a08(cpu);
  { let v = cpu.rf64(0xffffffd0u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0) / cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf64(0xffffffe0u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0xffffffc8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0) / cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf64(0xffffffd8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.edi; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11016b68(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11016b68); }
 let mut pc: u32 = 0x11016b68;
 loop { match pc {
 0x11016b68 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0xffffffa0u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11016b7d); f_110169ac(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.ebx = v; }
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.esi)); cpu.fpush(v); }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff0u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffb0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffb4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffb8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffbcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.rf64(0xffffffb8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf64(0xffffffd8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0xffffffb0u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf64(0xffffffd0u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffa0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffa4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffa8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffacu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v = cpu.rf64(0xffffffa8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0) / cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf64(0xffffffc8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0xffffffa0u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0) / cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf64(0xffffffc0u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0xffffffc0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xffffffc4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xffffffc8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11016c1c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11016c1c); }
 let mut pc: u32 = 0x11016c1c;
 loop { match pc {
 0x11016c1c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffff90u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = cpu.rf32(0x11016d3cu32); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0x0u32.wrapping_add(cpu.ebx)); cpu.set_st(0, v); }
  { let v = cpu.st(0) * cpu.rf64(0x8u32.wrapping_add(cpu.ebx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.rf64(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.set_st(0, v); }
  { let v = cpu.rf32(0x11016d40u32) - cpu.st(0); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.rf64(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.st(0) * cpu.rf64(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.set_st(0, v); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf64(0xfffffff0u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffa0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffa4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffa8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffacu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffa0u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11016c87); f_11016d48(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.st(0) * cpu.rf32(0x11016d44u32); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf64(0xffffffd8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = 0xffffffa0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11016c9a); f_11016988(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11016ca6); f_110150f0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0xffffffd0u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11016cb7); f_11013e24(cpu);
  { let v = cpu.st(0) * cpu.rf64(0xffffffd0u32.wrapping_add(cpu.ebp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.st(0) + cpu.rf64(0x8u32.wrapping_add(cpu.ebx)); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf64(0xffffffc8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11016cce); f_11014f28(cpu);
  { let v = cpu.st(0) * cpu.rf64(0xffffffd0u32.wrapping_add(cpu.ebp)); cpu.set_st(0, v); }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = 0xffffff90u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.ebx)) - cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf64(0xffffffc0u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0xffffffc0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffff90u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffc4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffff94u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffc8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffff98u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffff9cu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11016cfa); f_11016988(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v = cpu.st(0); cpu.wf64(0x0u32.wrapping_add(cpu.esp), v); cpu.fpop(); }
  cpu.push(0x11016d06); f_110147b4(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v = -cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(0); cpu.wf64(0xffffffb8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = 0xffffff90u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11016d17); f_11016d48(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf64(0xffffffb0u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0xffffffb0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xffffffb4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffb8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11016d3c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11016d3c); }
 let mut pc: u32 = 0x11016d3c;
 loop { match pc {
 0x11016d3c => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = (cpu.eax as u8).wrapping_add((cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), 0x0u8); }
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.unimplemented(0x11016d47, "Aas");
  f_11016d48(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11016d44(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11016d44); }
 let mut pc: u32 = 0x11016d44;
 loop { match pc {
 0x11016d44 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), ((cpu.ebx >> 8) as u8)); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  f_11016d48(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11016d48(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11016d48); }
 let mut pc: u32 = 0x11016d48;
 loop { match pc {
 0x11016d48 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff0u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x11028028u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x1102802cu32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x11028030u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x11028034u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.ebx)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if !cpu.zf { pc = 0x11016d8b; continue; }
  pc = 0x11016d80; continue;
 }
 0x11016d80 => {
  { let v = cpu.rf64(0x8u32.wrapping_add(cpu.ebx)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.rf64(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.fcom(a, b); cpu.fpop();  }
  { let v = cpu.fstatus(); cpu.set_ax(v); }
  { let v = (cpu.eax >> 8) & 0xff; let d = cpu.df; let o = cpu.of; cpu.set_flags(v); cpu.df = d; cpu.of = o; }
  if cpu.zf { pc = 0x11016d8f; continue; }
  pc = 0x11016d8b; continue;
 }
 0x11016d8b => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x11016d94; continue;
 }
 0x11016d8f => {
  { let v: u32 = 0x1u32; cpu.edx = v; }
  pc = 0x11016d94; continue;
 }
 0x11016d94 => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x11016da0; continue; }
  pc = 0x11016d98; continue;
 }
 0x11016d98 => {
  { let v = cpu.rf64(0x11016db8u32); cpu.fpush(v); }
  pc = 0x11016db3; continue;
 }
 0x11016da0 => {
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  cpu.push(0x11016db0); f_11013c58(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  pc = 0x11016db3; continue;
 }
 0x11016db3 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11016db8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11016db8); }
 let mut pc: u32 = 0x11016db8;
 loop { match pc {
 0x11016db8 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  f_11016dc0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
