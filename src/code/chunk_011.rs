#![allow(warnings)]
use recomp_runtime::Cpu;
use super::*;

pub fn f_11001000(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001000); }
 let mut pc: u32 = 0x11001000;
 loop { match pc {
 0x11001000 => {
  { let v: u32 = cpu.r32(0x1102505au32); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 2u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1102505eu32, v); }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esp)), 0x1u32); }
  if !cpu.zf { pc = 0x11001098; continue; }
  pc = 0x11001018; continue;
 }
 0x11001018 => {
  { cpu.sub8(cpu.r8(0x11025072u32), 0x0u8); }
  if cpu.zf { pc = 0x11001045; continue; }
  pc = 0x11001021; continue;
 }
 0x11001021 => {
  cpu.push(0x11001026); f_1102423f(cpu);
  { let v: u32 = 0x11025073u32; cpu.edx = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0x80000000u32); cpu.eax = v; }
  if cpu.zf { pc = 0x11001037; continue; }
  pc = 0x11001032; continue;
 }
 0x11001032 => {
  { let v: u32 = 0x11025093u32; cpu.edx = v; }
  pc = 0x11001037; continue;
 }
 0x11001037 => {
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1100103d); f_11019c88(cpu);
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x1100110c; continue;
 }
 0x11001045 => {
  { let v: u8 = cpu.inc8(cpu.r8(0x11025072u32)); cpu.w8(0x11025072u32, v); }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esp)), 0x1u32); }
  if !cpu.zf { pc = 0x1100106b; continue; }
  pc = 0x11001052; continue;
 }
 0x11001052 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x1102a89cu32; cpu.edi = v; }
  { let v: u32 = 0x1102b5d4u32; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edi); }
  if (cpu.cf || cpu.zf) { pc = 0x11001069; continue; }
  pc = 0x11001064; continue;
 }
 0x11001064 => {
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.edi); cpu.ecx = v; }
  { cpu.df = false; }
  { cpu.stos(1, true); }
  pc = 0x11001069; continue;
 }
 0x11001069 => {
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  pc = 0x1100106b; continue;
 }
 0x1100106b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1102506eu32, v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x11025066u32, v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1102506au32, v); }
  { let v: u32 = cpu.edx.wrapping_sub(0x4u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1102ab0cu32, v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x11001097); f_1100590a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11001098; continue;
 }
 0x11001098 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.esp)), 0x0u32); }
  if !cpu.zf { pc = 0x110010d4; continue; }
  pc = 0x1100109f; continue;
 }
 0x1100109f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0x1102506eu32)); }
  if cpu.zf { pc = 0x110010d4; continue; }
  pc = 0x110010ad; continue;
 }
 0x110010ad => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x11025066u32, v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1102506au32, v); }
  { let v: u32 = cpu.edx.wrapping_sub(0x4u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1102ab0cu32, v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x110010d3); f_1100590a(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x110010d4; continue;
 }
 0x110010d4 => {
  { let v = 0x1102502cu32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x11025062u32, v); }
  cpu.push(0x110010e7); f_1101b904(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x4u32); cpu.esp = v; }
  { cpu.and32(cpu.r32(0x8u32.wrapping_add(cpu.esp)), 0xfffffffeu32); }
  if !cpu.zf { pc = 0x1100110c; continue; }
  pc = 0x110010f4; continue;
 }
 0x110010f4 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x11025066u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x1102506au32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.edx), v); }
  pc = 0x1100110c; continue;
 }
 0x1100110c => {
  { let v: u32 = cpu.or32(cpu.r32(0x8u32.wrapping_add(cpu.esp)), 0x0u32); cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  if !cpu.zf { pc = 0x11001118; continue; }
  pc = 0x11001113; continue;
 }
 0x11001113 => {
  cpu.push(0x11001118); f_110184b0(cpu);
  pc = 0x11001118; continue;
 }
 0x11001118 => {
  cpu.esp = cpu.esp.wrapping_add(16);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001120(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001120); }
 let mut pc: u32 = 0x11001120;
 loop { match pc {
 0x11001120 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100112d); f_1101043c(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0x110250f8u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0x28u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1100113d); f_11001de8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = 0x2u32; cpu.w32(0x33u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001154(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001154); }
 let mut pc: u32 = 0x11001154;
 loop { match pc {
 0x11001154 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x110250c8u32)); }
  if cpu.zf { pc = 0x1100116d; continue; }
  pc = 0x11001166; continue;
 }
 0x11001166 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  let t = cpu.r32(0x3cu32.wrapping_add(cpu.eax)); cpu.push(0x1100116c); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1100116d; continue;
 }
 0x1100116d => {
  { cpu.sub32(cpu.ebx, 0xau32); }
  if !cpu.zf { pc = 0x1100117a; continue; }
  pc = 0x11001172; continue;
 }
 0x11001172 => {
  { let v = 0xdu32; cpu.push(v); }
  cpu.push(0x11001179); f_11001d40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1100117a; continue;
 }
 0x1100117a => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11001180); f_11001d40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001184(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001184); }
 let mut pc: u32 = 0x11001184;
 loop { match pc {
 0x11001184 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x2bu32.wrapping_add(cpu.ebx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x2au32.wrapping_add(cpu.ebx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x29u32.wrapping_add(cpu.ebx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x28u32.wrapping_add(cpu.ebx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110011a8); f_11001e5c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x2cu32.wrapping_add(cpu.ebx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110011b6); f_110018d0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x32u32.wrapping_add(cpu.ebx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x31u32.wrapping_add(cpu.ebx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110011c8); f_11001bf4(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x33u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110011d4); f_11002304(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110011d8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110011d8); }
 let mut pc: u32 = 0x110011d8;
 loop { match pc {
 0x110011d8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x28u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110011e7); f_11001de8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110011ec(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110011ec); }
 let mut pc: u32 = 0x110011ec;
 loop { match pc {
 0x110011ec => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x110250c8u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11001203; continue; }
  pc = 0x110011fc; continue;
 }
 0x110011fc => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  let t = cpu.r32(0x38u32.wrapping_add(cpu.edx)); cpu.push(0x11001202); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11001203; continue;
 }
 0x11001203 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  let t = cpu.r32(0x34u32.wrapping_add(cpu.ecx)); cpu.push(0x11001209); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x110250c8u32, v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001214(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001214); }
 let mut pc: u32 = 0x11001214;
 loop { match pc {
 0x11001214 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  if !cpu.zf { pc = 0x1100122e; continue; }
  pc = 0x11001222; continue;
 }
 0x11001222 => {
  { let v: u32 = 0x43u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1100122d); f_11010974(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1100122e; continue;
 }
 0x1100122e => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebx); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100123a); f_1100ebfc(cpu);
  { let v: u32 = 0x110250dcu32; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = 0x110250e8u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11001252); f_11001120(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1102adecu32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11001260); f_11010eec(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x3fu32.wrapping_add(cpu.ebx), v); }
  { let v = 0x2000u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11001273); f_11010b6c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0x110250ccu32), 0x0u32); }
  if !cpu.zf { pc = 0x11001289; continue; }
  pc = 0x1100127f; continue;
 }
 0x1100127f => {
  cpu.push(0x11001284); f_110108f8(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x110250ccu32, v); }
  pc = 0x11001289; continue;
 }
 0x11001289 => {
  { let v: u32 = cpu.r32(0x110250ccu32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11001297); f_11010b6c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110013e4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110013e4); }
 let mut pc: u32 = 0x110013e4;
 loop { match pc {
 0x110013e4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.and32(cpu.edx, cpu.r32(0x110250ccu32)); cpu.edx = v; }
  if cpu.zf { pc = 0x1100141d; continue; }
  pc = 0x110013fc; continue;
 }
 0x110013fc => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0x110250c8u32)); }
  if cpu.zf { pc = 0x11001413; continue; }
  pc = 0x1100140c; continue;
 }
 0x1100140c => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  let t = cpu.r32(0x3cu32.wrapping_add(cpu.eax)); cpu.push(0x11001412); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11001413; continue;
 }
 0x11001413 => {
  { let v: u32 = cpu.edi; cpu.w32(0x33u32.wrapping_add(cpu.esi), v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1100141c); f_11002304(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1100141d; continue;
 }
 0x1100141d => {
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
pub fn f_11001438(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001438); }
 let mut pc: u32 = 0x11001438;
 loop { match pc {
 0x11001438 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.and32(cpu.edx, cpu.r32(0x110250ccu32)); cpu.edx = v; }
  if cpu.zf { pc = 0x1100146d; continue; }
  pc = 0x1100144f; continue;
 }
 0x1100144f => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x110250c8u32)); }
  if cpu.zf { pc = 0x11001466; continue; }
  pc = 0x1100145f; continue;
 }
 0x1100145f => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  let t = cpu.r32(0x3cu32.wrapping_add(cpu.edx)); cpu.push(0x11001465); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11001466; continue;
 }
 0x11001466 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1100146c); f_110018d0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1100146d; continue;
 }
 0x1100146d => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001488(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001488); }
 let mut pc: u32 = 0x11001488;
 loop { match pc {
 0x11001488 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.and32(cpu.edx, cpu.r32(0x110250ccu32)); cpu.edx = v; }
  if cpu.zf { pc = 0x110014c4; continue; }
  pc = 0x110014a0; continue;
 }
 0x110014a0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x110250c8u32)); }
  if cpu.zf { pc = 0x110014ba; continue; }
  pc = 0x110014b3; continue;
 }
 0x110014b3 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  let t = cpu.r32(0x3cu32.wrapping_add(cpu.edx)); cpu.push(0x110014b9); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x110014ba; continue;
 }
 0x110014ba => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110014c1); f_11001bf4(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x110014c4; continue;
 }
 0x110014c4 => {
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
pub fn f_110014e8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110014e8); }
 let mut pc: u32 = 0x110014e8;
 loop { match pc {
 0x110014e8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.and32(cpu.edx, cpu.r32(0x110250ccu32)); cpu.edx = v; }
  if cpu.zf { pc = 0x1100151d; continue; }
  pc = 0x110014ff; continue;
 }
 0x110014ff => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x110250c8u32)); }
  if cpu.zf { pc = 0x11001516; continue; }
  pc = 0x1100150f; continue;
 }
 0x1100150f => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  let t = cpu.r32(0x3cu32.wrapping_add(cpu.edx)); cpu.push(0x11001515); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11001516; continue;
 }
 0x11001516 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1100151c); f_110018b4(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1100151d; continue;
 }
 0x1100151d => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001538(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001538); }
 let mut pc: u32 = 0x11001538;
 loop { match pc {
 0x11001538 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.and32(cpu.edx, cpu.r32(0x110250ccu32)); cpu.edx = v; }
  if cpu.zf { pc = 0x1100156d; continue; }
  pc = 0x1100154f; continue;
 }
 0x1100154f => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x110250c8u32)); }
  if cpu.zf { pc = 0x11001566; continue; }
  pc = 0x1100155f; continue;
 }
 0x1100155f => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  let t = cpu.r32(0x3cu32.wrapping_add(cpu.edx)); cpu.push(0x11001565); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11001566; continue;
 }
 0x11001566 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1100156c); f_11001898(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1100156d; continue;
 }
 0x1100156d => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001588(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001588); }
 let mut pc: u32 = 0x11001588;
 loop { match pc {
 0x11001588 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)).wrapping_add(0x0u32); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add(((cpu.edx >> 8) as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1))).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11001596; continue; }
  pc = 0x11001596; continue;
 }
 0x11001596 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.sub8((cpu.eax as u8), 0x0u8); }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x4000000u32).wrapping_add((cpu.eax as u8)); cpu.w8(0x4000000u32, v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.add8((cpu.eax as u8), ((cpu.edx >> 8) as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.adc32(cpu.eax, 0x11100u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esp = v; }
  { let v: u8 = cpu.add8(cpu.r8(0x6fu32.wrapping_add(cpu.ebx)), ((cpu.eax >> 8) as u8)); cpu.w8(0x6fu32.wrapping_add(cpu.ebx), v); }
  cpu.unimplemented(0x110015ba, "Outsb");
  if !cpu.cf { pc = 0x11001631; continue; }
  pc = 0x110015bd; continue;
 }
 0x110015bd => {
  if cpu.cf { pc = 0x11001624; continue; }
  pc = 0x110015bf; continue;
 }
 0x110015bf => {
  { cpu.popad(); }
  cpu.unimplemented(0x110015c0, "Insd");
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x17u32.wrapping_add(cpu.ebx)).wrapping_add(((cpu.edx >> 8) as u8)); cpu.w8(0x17u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.eax))); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11001624 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x110250f8u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x110250c8u32, v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1100164c); f_110106ac(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11001657); f_1100ec8c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.esi, 0x2u32); }
  if cpu.zf { pc = 0x11001670; continue; }
  pc = 0x11001662; continue;
 }
 0x11001631 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x110250f8u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x110250c8u32, v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1100164c); f_110106ac(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11001657); f_1100ec8c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.esi, 0x2u32); }
  if cpu.zf { pc = 0x11001670; continue; }
  pc = 0x11001662; continue;
 }
 0x11001662 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x43u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1100166d); f_110109c8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x11001670; continue;
 }
 0x11001670 => {
  { cpu.and32(cpu.esi, 0x1u32); }
  if cpu.zf { pc = 0x1100167f; continue; }
  pc = 0x11001678; continue;
 }
 0x11001678 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100167e); f_11018cd0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1100167f; continue;
 }
 0x1100167f => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001683(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001683); }
 let mut pc: u32 = 0x11001683;
 loop { match pc {
 0x110015f0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.eax), v); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x1100167f; continue; }
  pc = 0x11001608; continue;
 }
 0x11001608 => {
  { let v: u32 = 0x110250dcu32; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0x110250e8u32; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x3fu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1102adecu32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11001626); f_11010eec(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x110250f8u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x110250c8u32, v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1100164c); f_110106ac(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11001657); f_1100ec8c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.esi, 0x2u32); }
  if cpu.zf { pc = 0x11001670; continue; }
  pc = 0x11001662; continue;
 }
 0x11001662 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0x43u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1100166d); f_110109c8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x11001670; continue;
 }
 0x11001670 => {
  { cpu.and32(cpu.esi, 0x1u32); }
  if cpu.zf { pc = 0x1100167f; continue; }
  pc = 0x11001678; continue;
 }
 0x11001678 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100167e); f_11018cd0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1100167f; continue;
 }
 0x1100167f => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11001683 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)).wrapping_add(0xffffffbdu32); cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  cpu.poll(); pc = 0x110015f0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1100168d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100168d); }
 let mut pc: u32 = 0x1100168d;
 loop { match pc {
 0x1100168d => {
  cpu.unimplemented(0x1100168d, "Aaa");
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add(((cpu.edx >> 8) as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)).wrapping_add(((cpu.edx >> 8) as u8)); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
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
  { let v: u8 = ((cpu.ecx >> 8) as u8).wrapping_add((cpu.ebx as u8)); cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  { cpu.push(0x2b); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u8 = cpu.r8(0x6fu32.wrapping_add(cpu.ebx)).wrapping_add(((cpu.eax >> 8) as u8)); cpu.w8(0x6fu32.wrapping_add(cpu.ebx), v); }
  cpu.unimplemented(0x110016bf, "Outsb");
  cpu.unimplemented(0x110016c0, "Bound");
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
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.eax), v); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x11001717; continue; }
  pc = 0x110016f1; continue;
 }
 0x110016f1 => {
  { let v: u32 = 0x110250f8u32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x110250c8u32, v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11001707); f_110106ac(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if cpu.zf { pc = 0x11001717; continue; }
  pc = 0x11001710; continue;
 }
 0x11001710 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11001716); f_11018cd0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11001717; continue;
 }
 0x11001717 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001700(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001700); }
 let mut pc: u32 = 0x11001700;
 loop { match pc {
 0x11001700 => {
  { let v: u8 = cpu.r8(0xffffffe8u32.wrapping_add(cpu.ebx)).wrapping_add((cpu.edx as u8)); cpu.w8(0xffffffe8u32.wrapping_add(cpu.ebx), v); }
  { cpu.movs(4, false); }
  cpu.unimplemented(0x11001704, "Out");
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if cpu.zf { pc = 0x11001717; continue; }
  pc = 0x11001710; continue;
 }
 0x11001710 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11001716); f_11018cd0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11001717; continue;
 }
 0x11001717 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1100171a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100171a); }
 let mut pc: u32 = 0x1100171a;
 loop { match pc {
 0x1100171a => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001721(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001721); }
 let mut pc: u32 = 0x11001721;
 loop { match pc {
 0x11001721 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001726(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001726); }
 let mut pc: u32 = 0x11001726;
 loop { match pc {
 0x11001726 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1100172b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100172b); }
 let mut pc: u32 = 0x1100172b;
 loop { match pc {
 0x1100172b => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_sub((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.eax))); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) ^ (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  if !cpu.cf { pc = 0x11001739; continue; }
  pc = 0x11001739; continue;
 }
 0x11001739 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.sub8((cpu.eax as u8), 0x0u8); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x11101u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1))).wrapping_add(((cpu.ecx >> 8) as u8)); cpu.w8(0x11101u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u8 = cpu.add8(cpu.r8(0x74u32.wrapping_add(cpu.ebx)), ((cpu.edx >> 8) as u8)); cpu.w8(0x74u32.wrapping_add(cpu.ebx), v); }
  if cpu.cf { pc = 0x110017c4; continue; }
  pc = 0x1100175f; continue;
 }
 0x1100175f => {
  { cpu.popad(); }
  cpu.unimplemented(0x11001760, "Insd");
  cpu.unimplemented(0x11001761, "Bound");
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.ecx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.eax))); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) ^ (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x0u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11001781; continue; }
  pc = 0x11001781; continue;
 }
 0x11001781 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  { cpu.sub8((cpu.eax as u8), 0x0u8); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(cpu.r8(0x0u32.wrapping_add(cpu.eax))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x2bu32; cpu.esp = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u8 = cpu.add8(cpu.r8(0x73u32.wrapping_add(cpu.edi)), ((cpu.ecx >> 8) as u8)); cpu.w8(0x73u32.wrapping_add(cpu.edi), v); }
  if cpu.zf { pc = 0x11001819; continue; }
  pc = 0x110017a7; continue;
 }
 0x110017a7 => {
  { cpu.popad(); }
  cpu.unimplemented(0x110017a9, "Insd");
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = (cpu.ebx as u8).wrapping_add((cpu.eax as u8)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { cpu.pop(); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.pop(); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.eax))); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) ^ (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  if !cpu.cf { pc = 0x110017d1; continue; }
  pc = 0x110017d1; continue;
 }
 0x110017c4 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add(((cpu.edx >> 8) as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)).wrapping_add(((cpu.edx >> 8) as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x110017d1; continue;
 }
 0x110017d1 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.unimplemented(0x110017eb, "Enter");
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.sub8((cpu.eax as u8), 0x0u8); }
  { let v: u32 = cpu.imul2_32(cpu.r32(0x73u32.wrapping_add(cpu.edi)), 0x0u32); cpu.ebp = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  f_11001804(cpu); return;
 }
 0x11001819 => {
  { cpu.pop(); }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11001822; continue;
 }
 0x11001822 => {
  cpu.push(0x11001827); f_11002520(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x1u32); cpu.eax = v; }
  if cpu.cf { pc = 0x1100183a; continue; }
  pc = 0x1100182e; continue;
 }
 0x1100182e => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x7u32); cpu.eax = v; }
  if cpu.zf { pc = 0x11001844; continue; }
  pc = 0x11001833; continue;
 }
 0x11001833 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x5u32); cpu.eax = v; }
  if cpu.zf { pc = 0x11001866; continue; }
  pc = 0x11001838; continue;
 }
 0x11001838 => {
  pc = 0x11001874; continue;
 }
 0x1100183a => {
  cpu.push(0x1100183f); f_11002520(cpu);
  { cpu.sub32(cpu.eax, 0x4bu32); }
  if !cpu.zf { cpu.poll(); pc = 0x11001822; continue; }
  pc = 0x11001844; continue;
 }
 0x11001844 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { cpu.poll(); pc = 0x11001822; continue; }
  pc = 0x11001848; continue;
 }
 0x11001848 => {
  { let v = 0x8u32; cpu.push(v); }
  cpu.push(0x1100184f); f_11001d40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x20u32; cpu.push(v); }
  cpu.push(0x11001857); f_11001d40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x8u32; cpu.push(v); }
  cpu.push(0x1100185f); f_11001d40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x11001822; continue;
 }
 0x11001866 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = 0x2u32.wrapping_add(cpu.edi); cpu.eax = v; }
  pc = 0x11001890; continue;
 }
 0x11001874 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { cpu.sub32(cpu.ebx, cpu.edx); }
  if (cpu.sf == cpu.of) { cpu.poll(); pc = 0x11001822; continue; }
  pc = 0x1100187c; continue;
 }
 0x1100187c => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11001882); f_11001d40(cpu);
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  cpu.poll(); pc = 0x11001822; continue;
 }
 0x11001890 => {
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
pub fn f_11001773(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001773); }
 let mut pc: u32 = 0x11001773;
 loop { match pc {
 0x11001773 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add(((cpu.edx >> 8) as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1))).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11001781; continue; }
  pc = 0x11001781; continue;
 }
 0x11001781 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  { cpu.sub8((cpu.eax as u8), 0x0u8); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = (cpu.eax as u8).wrapping_add(cpu.r8(0x0u32.wrapping_add(cpu.eax))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x2bu32; cpu.esp = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.dec32(cpu.esp); cpu.esp = v; }
  { let v: u8 = cpu.add8(cpu.r8(0x73u32.wrapping_add(cpu.edi)), ((cpu.ecx >> 8) as u8)); cpu.w8(0x73u32.wrapping_add(cpu.edi), v); }
  if cpu.zf { pc = 0x11001819; continue; }
  pc = 0x110017a7; continue;
 }
 0x110017a7 => {
  { cpu.popad(); }
  cpu.unimplemented(0x110017a9, "Insd");
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = (cpu.ebx as u8).wrapping_add((cpu.eax as u8)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { cpu.pop(); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.pop(); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.eax))); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) ^ (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  if !cpu.cf { pc = 0x110017d1; continue; }
  pc = 0x110017d1; continue;
 }
 0x110017d1 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.unimplemented(0x110017eb, "Enter");
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.sub8((cpu.eax as u8), 0x0u8); }
  { let v: u32 = cpu.imul2_32(cpu.r32(0x73u32.wrapping_add(cpu.edi)), 0x0u32); cpu.ebp = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  f_11001804(cpu); return;
 }
 0x11001819 => {
  { cpu.pop(); }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11001822; continue;
 }
 0x11001822 => {
  cpu.push(0x11001827); f_11002520(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x1u32); cpu.eax = v; }
  if cpu.cf { pc = 0x1100183a; continue; }
  pc = 0x1100182e; continue;
 }
 0x1100182e => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x7u32); cpu.eax = v; }
  if cpu.zf { pc = 0x11001844; continue; }
  pc = 0x11001833; continue;
 }
 0x11001833 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x5u32); cpu.eax = v; }
  if cpu.zf { pc = 0x11001866; continue; }
  pc = 0x11001838; continue;
 }
 0x11001838 => {
  pc = 0x11001874; continue;
 }
 0x1100183a => {
  cpu.push(0x1100183f); f_11002520(cpu);
  { cpu.sub32(cpu.eax, 0x4bu32); }
  if !cpu.zf { cpu.poll(); pc = 0x11001822; continue; }
  pc = 0x11001844; continue;
 }
 0x11001844 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { cpu.poll(); pc = 0x11001822; continue; }
  pc = 0x11001848; continue;
 }
 0x11001848 => {
  { let v = 0x8u32; cpu.push(v); }
  cpu.push(0x1100184f); f_11001d40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x20u32; cpu.push(v); }
  cpu.push(0x11001857); f_11001d40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x8u32; cpu.push(v); }
  cpu.push(0x1100185f); f_11001d40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x11001822; continue;
 }
 0x11001866 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = 0x2u32.wrapping_add(cpu.edi); cpu.eax = v; }
  pc = 0x11001890; continue;
 }
 0x11001874 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { cpu.sub32(cpu.ebx, cpu.edx); }
  if (cpu.sf == cpu.of) { cpu.poll(); pc = 0x11001822; continue; }
  pc = 0x1100187c; continue;
 }
 0x1100187c => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11001882); f_11001d40(cpu);
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  cpu.poll(); pc = 0x11001822; continue;
 }
 0x11001890 => {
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
pub fn f_110017c3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110017c3); }
 let mut pc: u32 = 0x110017c3;
 loop { match pc {
 0x110017c3 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add(((cpu.edx >> 8) as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)).wrapping_add(((cpu.edx >> 8) as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = (cpu.eax as u8) ^ 0x0u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.unimplemented(0x110017eb, "Enter");
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.sub8((cpu.eax as u8), 0x0u8); }
  { let v: u32 = cpu.imul2_32(cpu.r32(0x73u32.wrapping_add(cpu.edi)), 0x0u32); cpu.ebp = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  f_11001804(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001804(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001804); }
 let mut pc: u32 = 0x11001804;
 loop { match pc {
 0x11001804 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = 0x2u32.wrapping_add(cpu.edi); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11001822; continue;
 }
 0x11001822 => {
  cpu.push(0x11001827); f_11002520(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x1u32); cpu.eax = v; }
  if cpu.cf { pc = 0x1100183a; continue; }
  pc = 0x1100182e; continue;
 }
 0x1100182e => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x7u32); cpu.eax = v; }
  if cpu.zf { pc = 0x11001844; continue; }
  pc = 0x11001833; continue;
 }
 0x11001833 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x5u32); cpu.eax = v; }
  if cpu.zf { pc = 0x11001866; continue; }
  pc = 0x11001838; continue;
 }
 0x11001838 => {
  pc = 0x11001874; continue;
 }
 0x1100183a => {
  cpu.push(0x1100183f); f_11002520(cpu);
  { cpu.sub32(cpu.eax, 0x4bu32); }
  if !cpu.zf { cpu.poll(); pc = 0x11001822; continue; }
  pc = 0x11001844; continue;
 }
 0x11001844 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { cpu.poll(); pc = 0x11001822; continue; }
  pc = 0x11001848; continue;
 }
 0x11001848 => {
  { let v = 0x8u32; cpu.push(v); }
  cpu.push(0x1100184f); f_11001d40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x20u32; cpu.push(v); }
  cpu.push(0x11001857); f_11001d40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x8u32; cpu.push(v); }
  cpu.push(0x1100185f); f_11001d40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x11001822; continue;
 }
 0x11001866 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = 0x2u32.wrapping_add(cpu.edi); cpu.eax = v; }
  pc = 0x11001890; continue;
 }
 0x11001874 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { cpu.sub32(cpu.ebx, cpu.edx); }
  if (cpu.sf == cpu.of) { cpu.poll(); pc = 0x11001822; continue; }
  pc = 0x1100187c; continue;
 }
 0x1100187c => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11001882); f_11001d40(cpu);
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  cpu.poll(); pc = 0x11001822; continue;
 }
 0x11001890 => {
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
pub fn f_11001898(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001898); }
 let mut pc: u32 = 0x11001898;
 loop { match pc {
 0x11001898 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u8 = cpu.r8(0x11025140u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8) & 0x70u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8) & 0x8fu8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.edx as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x11025140u32, v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110018b4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110018b4); }
 let mut pc: u32 = 0x110018b4;
 loop { match pc {
 0x110018b4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u8 = cpu.r8(0x11025140u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8) & 0x8fu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shl32(cpu.edx, 4u32); cpu.edx = v; }
  { let v: u8 = (cpu.edx as u8) & 0x7fu8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.edx as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x11025140u32, v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110018d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110018d0); }
 let mut pc: u32 = 0x110018d0;
 loop { match pc {
 0x110018d0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x11025140u32, v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110018e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110018e0); }
 let mut pc: u32 = 0x110018e0;
 loop { match pc {
 0x110018e0 => {
  { let v: u8 = cpu.or8(cpu.r8(0x11025140u32), 0x8u8); cpu.w8(0x11025140u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110018e8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110018e8); }
 let mut pc: u32 = 0x110018e8;
 loop { match pc {
 0x110018e8 => {
  { let v: u8 = cpu.and8(cpu.r8(0x11025140u32), 0xf7u8); cpu.w8(0x11025140u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110018f0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110018f0); }
 let mut pc: u32 = 0x110018f0;
 loop { match pc {
 0x110018f0 => {
  { let v: u8 = cpu.r8(0x11025141u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x11025140u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110018fc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110018fc); }
 let mut pc: u32 = 0x110018fc;
 loop { match pc {
 0x110018fc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x110019c4u32; cpu.push(v); }
  cpu.push(0x11001913); f_11007f2c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001918(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001918); }
 let mut pc: u32 = 0x11001918;
 loop { match pc {
 0x11001918 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffff6cu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0x8u32.wrapping_add(cpu.esi))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110019bd; continue; }
  pc = 0x11001937; continue;
 }
 0x11001937 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0xffffff6cu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); }
  if (cpu.sf == cpu.of) { pc = 0x11001961; continue; }
  pc = 0x11001947; continue;
 }
 0x11001947 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u8 = cpu.r8(0x11025140u32); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0x2u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x11001947; continue; }
  pc = 0x11001961; continue;
 }
 0x11001961 => {
  { let v: u16 = cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = 0x1u16; cpu.w16(0xfffffffau32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = 0x0u16; cpu.w16(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = 0x0u16; cpu.w16(0xfffffff6u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u16 = cpu.sub16((cpu.ecx as u16), (cpu.eax as u16)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u16 = cpu.r16(0x4u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xfffffff2u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xffffffeeu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0xffffff6cu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1102a8acu32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110019b7); f_11024233(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  pc = 0x110019bd; continue;
 }
 0x110019bd => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110019c4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110019c4); }
 let mut pc: u32 = 0x110019c4;
 loop { match pc {
 0x110019c4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffecu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x1102513cu32; cpu.edi = v; }
  { let v: u8 = 0x0u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffecu32.wrapping_add(cpu.ebp); cpu.ebx = v; }
  cpu.push(0x110019de); f_11002acc(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x110019e5); f_11002aec(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  pc = 0x11001acc; continue;
 }
 0x110019f6 => {
  { let v: u32 = 0x1u32; cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.sub8((cpu.edx as u8), 0x7u8); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x11001a18; continue; }
  pc = 0x11001a08; continue;
 }
 0x11001a08 => {
  { let v: u8 = cpu.dec8((cpu.edx as u8)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x11001a2d; continue; }
  pc = 0x11001a0c; continue;
 }
 0x11001a0c => {
  { let v: u8 = cpu.sub8((cpu.edx as u8), 0x2u8); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x11001a4f; continue; }
  pc = 0x11001a11; continue;
 }
 0x11001a11 => {
  { let v: u8 = cpu.sub8((cpu.edx as u8), 0x3u8); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x11001a40; continue; }
  pc = 0x11001a16; continue;
 }
 0x11001a16 => {
  pc = 0x11001a5b; continue;
 }
 0x11001a18 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11001a1e); f_11001918(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x64u32; cpu.push(v); }
  { let v = 0xbb8u32; cpu.push(v); }
  cpu.push(0x11001a2b); f_1102402f(cpu);
  pc = 0x11001a5f; continue;
 }
 0x11001a2d => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11001a33); f_11001918(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ebx))); }
  if (cpu.sf == cpu.of) { pc = 0x11001a5f; continue; }
  pc = 0x11001a3c; continue;
 }
 0x11001a3c => {
  { let v: u32 = cpu.dec32(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x11001a5f; continue;
 }
 0x11001a40 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11001a46); f_11001918(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x11001a5f; continue;
 }
 0x11001a4f => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11001a55); f_11001918(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x4u32.wrapping_add(cpu.ebx))); cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  pc = 0x11001a5f; continue;
 }
 0x11001a5b => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x11001a5f; continue;
 }
 0x11001a5f => {
  { let v: u32 = cpu.inc32(cpu.r32(0xcu32.wrapping_add(cpu.ebx))); cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11001a6c; continue; }
  pc = 0x11001a66; continue;
 }
 0x11001a66 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  pc = 0x11001a6c; continue;
 }
 0x11001a6c => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.r32(0x8u32.wrapping_add(cpu.ebx))); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0x20u32); }
  if (cpu.sf != cpu.of) { pc = 0x11001a7e; continue; }
  pc = 0x11001a77; continue;
 }
 0x11001a77 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11001a7d); f_11001918(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11001a7e; continue;
 }
 0x11001a7e => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.edi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x0u32.wrapping_add(cpu.ebx))); }
  if (cpu.sf == cpu.of) { pc = 0x11001a9d; continue; }
  pc = 0x11001a87; continue;
 }
 0x11001a87 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11001a8d); f_11001918(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x11025138u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)).wrapping_add(cpu.edx); cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  pc = 0x11001a9d; continue;
 }
 0x11001a9d => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.edi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x4u32.wrapping_add(cpu.ebx))); }
  if (cpu.sf == cpu.of) { pc = 0x11001acc; continue; }
  pc = 0x11001aa7; continue;
 }
 0x11001aa7 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11001aad); f_11001918(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.edi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.edi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x11001ac6); f_1100284c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0x4u32.wrapping_add(cpu.ebx))); cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  pc = 0x11001acc; continue;
 }
 0x11001acc => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)).wrapping_add(0xffffffffu32); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { cpu.poll(); pc = 0x110019f6; continue; }
  pc = 0x11001adb; continue;
 }
 0x11001adb => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11001ae1); f_11001918(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11001aee); f_1100275c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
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
pub fn f_11001b00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001b00); }
 let mut pc: u32 = 0x11001b00;
 loop { match pc {
 0x11001b00 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11001b0f); f_11002f40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11001b17); f_110019c4(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001b20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001b20); }
 let mut pc: u32 = 0x11001b20;
 loop { match pc {
 0x11001b20 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x11002664u32; cpu.push(v); }
  { let v = 0x11002690u32; cpu.push(v); }
  cpu.push(0x11001b3c); f_11006f94(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001b44(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001b44); }
 let mut pc: u32 = 0x11001b44;
 loop { match pc {
 0x11001b44 => {
  pc = 0x11001b4b; continue;
 }
 0x11001b46 => {
  cpu.push(0x11001b4b); f_11002520(cpu);
  pc = 0x11001b4b; continue;
 }
 0x11001b4b => {
  cpu.push(0x11001b50); f_110026b8(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x11001b46; continue; }
  pc = 0x11001b54; continue;
 }
 0x11001b54 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001b58(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001b58); }
 let mut pc: u32 = 0x11001b58;
 loop { match pc {
 0x11001b58 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  pc = 0x11001b6f; continue;
 }
 0x11001b64 => {
  { let v: u32 = (cpu.eax as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11001b6d); f_11001d40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x11001b6f; continue;
 }
 0x11001b6f => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x11001b64; continue; }
  pc = 0x11001b75; continue;
 }
 0x11001b75 => {
  cpu.push(0x11001b7a); f_11001b44(cpu);
  { let v: u32 = 0x1102a89cu32; cpu.ebx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11001b86; continue;
 }
 0x11001b86 => {
  cpu.push(0x11001b8b); f_11002520(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.sub32(cpu.eax, 0xdu32); }
  if cpu.zf { pc = 0x11001bc2; continue; }
  pc = 0x11001b92; continue;
 }
 0x11001b92 => {
  { cpu.sub32(cpu.edi, 0x8u32); }
  if cpu.zf { pc = 0x11001b9c; continue; }
  pc = 0x11001b97; continue;
 }
 0x11001b97 => {
  { cpu.sub32(cpu.edi, 0x7fu32); }
  if !cpu.zf { pc = 0x11001bb0; continue; }
  pc = 0x11001b9c; continue;
 }
 0x11001b9c => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x11001baa; continue; }
  pc = 0x11001ba0; continue;
 }
 0x11001ba0 => {
  { let v = 0x7u32; cpu.push(v); }
  cpu.push(0x11001ba7); f_11001d40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.poll(); pc = 0x11001b86; continue;
 }
 0x11001baa => {
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x11001b86; continue;
 }
 0x11001bb0 => {
  { cpu.sub32(cpu.esi, 0x8u32); }
  if (cpu.sf == cpu.of) { pc = 0x11001bbc; continue; }
  pc = 0x11001bb5; continue;
 }
 0x11001bb5 => {
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x11001bbc; continue;
 }
 0x11001bbc => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x11001b86; continue;
 }
 0x11001bc2 => {
  { cpu.sub32(cpu.esi, 0x8u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11001bce; continue; }
  pc = 0x11001bc7; continue;
 }
 0x11001bc7 => {
  { let v: u32 = 0x8u32; cpu.eax = v; }
  pc = 0x11001bd0; continue;
 }
 0x11001bce => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x11001bd0; continue;
 }
 0x11001bd0 => {
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v = 0xdu32; cpu.push(v); }
  cpu.push(0x11001bdb); f_11001d40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0xau32; cpu.push(v); }
  cpu.push(0x11001be3); f_11001d40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.push(0x11001be9); f_11001b44(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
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
pub fn f_11001bf4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001bf4); }
 let mut pc: u32 = 0x11001bf4;
 loop { match pc {
 0x11001bf4 => {
  { let v: u32 = 0x1102513cu32; cpu.ecx = v; }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.edx = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.ecx)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if cpu.cf { pc = 0x11001c3a; continue; }
  pc = 0x11001c17; continue;
 }
 0x11001c17 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.ecx)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11001c3a; continue; }
  pc = 0x11001c20; continue;
 }
 0x11001c20 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  if cpu.cf { pc = 0x11001c3a; continue; }
  pc = 0x11001c28; continue;
 }
 0x11001c28 => {
  { let v: u32 = cpu.r8(0x2u32.wrapping_add(cpu.ecx)) as u32; cpu.ecx = v; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11001c3a; continue; }
  pc = 0x11001c30; continue;
 }
 0x11001c30 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11001c37); f_1100275c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x11001c3a; continue;
 }
 0x11001c3a => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001c40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001c40); }
 let mut pc: u32 = 0x11001c40;
 loop { match pc {
 0x11001c40 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11001c5e); f_11001d88(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11001c69; continue; }
  pc = 0x11001c65; continue;
 }
 0x11001c65 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11001c92; continue;
 }
 0x11001c69 => {
  { let v: u32 = cpu.esi.wrapping_sub(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.ebx, cpu.r32(0x14u32.wrapping_add(cpu.ebp))); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11001c8d; continue; }
  pc = 0x11001c72; continue;
 }
 0x11001c72 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11001c7e); f_1100299c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.r32(0x14u32.wrapping_add(cpu.ebp))); }
  if (cpu.zf || cpu.sf != cpu.of) { cpu.poll(); pc = 0x11001c72; continue; }
  pc = 0x11001c8d; continue;
 }
 0x11001c8d => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x11001c92; continue;
 }
 0x11001c92 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001c98(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001c98); }
 let mut pc: u32 = 0x11001c98;
 loop { match pc {
 0x11001c98 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11001cb6); f_11001d88(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11001cc1; continue; }
  pc = 0x11001cbd; continue;
 }
 0x11001cbd => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11001cea; continue;
 }
 0x11001cc1 => {
  { let v: u32 = cpu.esi.wrapping_sub(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.ebx, cpu.r32(0x14u32.wrapping_add(cpu.ebp))); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11001ce5; continue; }
  pc = 0x11001cca; continue;
 }
 0x11001cca => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11001cd6); f_110028e4(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.r32(0x14u32.wrapping_add(cpu.ebp))); }
  if (cpu.zf || cpu.sf != cpu.of) { cpu.poll(); pc = 0x11001cca; continue; }
  pc = 0x11001ce5; continue;
 }
 0x11001ce5 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x11001cea; continue;
 }
 0x11001cea => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001cf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001cf0); }
 let mut pc: u32 = 0x11001cf0;
 loop { match pc {
 0x11001cf0 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u8 = cpu.r8(0x1102513fu32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = cpu.r8(0x1102513eu32); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11001d04); f_11002aec(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = cpu.r8(0x1102513cu32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x11001d13); f_1100284c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001d18(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001d18); }
 let mut pc: u32 = 0x11001d18;
 loop { match pc {
 0x11001d18 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u8 = cpu.r8(0x1102513fu32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = cpu.r8(0x1102513eu32); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11001d2c); f_11002aec(cpu);
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = cpu.r8(0x1102513cu32); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x11001d3b); f_1100284c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001d40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001d40); }
 let mut pc: u32 = 0x11001d40;
 loop { match pc {
 0x11001d40 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11001d57); f_110019c4(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001d60(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001d60); }
 let mut pc: u32 = 0x11001d60;
 loop { match pc {
 0x11001d60 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x11001d72; continue; }
  pc = 0x11001d6b; continue;
 }
 0x11001d6b => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x11025142u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x11001d72; continue;
 }
 0x11001d72 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11001d78); f_110021b0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x11025141u32); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x11025140u32, v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001d88(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001d88); }
 let mut pc: u32 = 0x11001d88;
 loop { match pc {
 0x11001d88 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r8(0x11025144u32) as u32; cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x11025143u32); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x11001dd7; continue; }
  pc = 0x11001db1; continue;
 }
 0x11001db1 => {
  { cpu.sub32(cpu.edi, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x11001dd7; continue; }
  pc = 0x11001db5; continue;
 }
 0x11001db5 => {
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x11001dd7; continue; }
  pc = 0x11001db9; continue;
 }
 0x11001db9 => {
  { cpu.sub32(cpu.edx, cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11001dd7; continue; }
  pc = 0x11001dbe; continue;
 }
 0x11001dbe => {
  { cpu.sub32(cpu.esi, cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11001dd7; continue; }
  pc = 0x11001dc3; continue;
 }
 0x11001dc3 => {
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (cpu.sf != cpu.of) { pc = 0x11001dd7; continue; }
  pc = 0x11001dc7; continue;
 }
 0x11001dc7 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11001dd7; continue; }
  pc = 0x11001dcb; continue;
 }
 0x11001dcb => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11001dd7; continue; }
  pc = 0x11001dcf; continue;
 }
 0x11001dcf => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11001dd7; continue; }
  pc = 0x11001dd3; continue;
 }
 0x11001dd3 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11001ddb; continue; }
  pc = 0x11001dd7; continue;
 }
 0x11001dd7 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11001de0; continue;
 }
 0x11001ddb => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x11001de0; continue;
 }
 0x11001de0 => {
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
pub fn f_11001de8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001de8); }
 let mut pc: u32 = 0x11001de8;
 loop { match pc {
 0x11001de8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x1102513cu32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x11025140u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u16 = cpu.r16(0x11025144u32); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.r8(0x11025146u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xau32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.inc8(cpu.r8(0x0u32.wrapping_add(cpu.ebx))); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.inc8(cpu.r8(0x1u32.wrapping_add(cpu.ebx))); cpu.w8(0x1u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.inc8(cpu.r8(0x2u32.wrapping_add(cpu.ebx))); cpu.w8(0x2u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.inc8(cpu.r8(0x3u32.wrapping_add(cpu.ebx))); cpu.w8(0x3u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x11001e24); f_11001e34(cpu);
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x9u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x11001e2c); f_11001e48(cpu);
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xau32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001e34(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001e34); }
 let mut pc: u32 = 0x11001e34;
 loop { match pc {
 0x11001e34 => {
  cpu.push(0x11001e39); f_11002acc(cpu);
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x1102513cu32); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001e48(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001e48); }
 let mut pc: u32 = 0x11001e48;
 loop { match pc {
 0x11001e48 => {
  cpu.push(0x11001e4d); f_11002aec(cpu);
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x1102513du32); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001e5c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001e5c); }
 let mut pc: u32 = 0x11001e5c;
 loop { match pc {
 0x11001e5c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x1102513cu32; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x11001eb4; continue; }
  pc = 0x11001e7b; continue;
 }
 0x11001e7b => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.ecx, cpu.ebx); }
  if (cpu.sf == cpu.of) { pc = 0x11001eb4; continue; }
  pc = 0x11001e84; continue;
 }
 0x11001e84 => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if (cpu.sf != cpu.of) { pc = 0x11001eb4; continue; }
  pc = 0x11001e88; continue;
 }
 0x11001e88 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u8 = cpu.r8(0x7u32.wrapping_add(cpu.edi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if (cpu.sf == cpu.of) { pc = 0x11001eb4; continue; }
  pc = 0x11001e91; continue;
 }
 0x11001e91 => {
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.sub32(cpu.ebx, cpu.eax); cpu.ebx = v; }
  if cpu.sf { pc = 0x11001eb4; continue; }
  pc = 0x11001e97; continue;
 }
 0x11001e97 => {
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  { let v: u32 = cpu.sub32(cpu.ebx, cpu.edx); cpu.ebx = v; }
  if cpu.sf { pc = 0x11001eb4; continue; }
  pc = 0x11001e9d; continue;
 }
 0x11001e9d => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x1u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x3u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11001eb1); f_1100275c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x11001eb4; continue;
 }
 0x11001eb4 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001ec0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001ec0); }
 let mut pc: u32 = 0x11001ec0;
 loop { match pc {
 0x11001ec0 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  cpu.push(0x11001ec9); f_11002acc(cpu);
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x11001ed2); f_11002aec(cpu);
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x2u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.esp)) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u8 = cpu.r8(0x1102513eu32); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.eax); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1102a8acu32); cpu.eax = v; }
  { let v = 0x20u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11001efe); f_11024047(cpu);
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u8 = cpu.r8(0x11025140u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x1102a8acu32); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11001f1d); f_11024041(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11001f24(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11001f24); }
 let mut pc: u32 = 0x11001f24;
 loop { match pc {
 0x11001f24 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v: u32 = 0x1102513cu32; cpu.esi = v; }
  { let v: u32 = cpu.esp; cpu.edi = v; }
  { let v: u32 = 0x1102a8acu32; cpu.ebp = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x0u8); }
  if !cpu.zf { pc = 0x11001fa4; continue; }
  pc = 0x11001f3c; continue;
 }
 0x11001f3c => {
  { cpu.sub8(cpu.r8(0x1u32.wrapping_add(cpu.esi)), 0x0u8); }
  if !cpu.zf { pc = 0x11001fa4; continue; }
  pc = 0x11001f42; continue;
 }
 0x11001f42 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if !cpu.zf { pc = 0x11001fa4; continue; }
  pc = 0x11001f51; continue;
 }
 0x11001f51 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x7u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x11001fa4; continue; }
  pc = 0x11001f60; continue;
 }
 0x11001f60 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x7u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.imul2_32(cpu.ebx, cpu.eax); cpu.ebx = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x20u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11001f8a); f_11024047(cpu);
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11001fa2); f_11024041(cpu);
  pc = 0x11002001; continue;
 }
 0x11001fa4 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.edx); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x2u32.wrapping_add(cpu.edi), v); }
  pc = 0x11001ff4; continue;
 }
 0x11001fc4 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = 0x20u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11001fd8); f_11024047(cpu);
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11001ff0); f_11024041(cpu);
  { let v: u16 = cpu.inc16(cpu.r16(0x2u32.wrapping_add(cpu.edi))); cpu.w16(0x2u32.wrapping_add(cpu.edi), v); }
  pc = 0x11001ff4; continue;
 }
 0x11001ff4 => {
  { let v: u32 = cpu.r16(0x2u32.wrapping_add(cpu.edi)) as i16 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { cpu.poll(); pc = 0x11001fc4; continue; }
  pc = 0x11002001; continue;
 }
 0x11002001 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  cpu.push(0x1100200a); f_11001bf4(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002014(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002014); }
 let mut pc: u32 = 0x11002014;
 loop { match pc {
 0x11002014 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r8(0x8u32.wrapping_add(cpu.ebp)) as u32; cpu.esi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x1102517au32; cpu.edx = v; }
  pc = 0x1100202e; continue;
 }
 0x1100202c => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  pc = 0x1100202e; continue;
 }
 0x1100202e => {
  { cpu.sub32(cpu.eax, 0x7u32); }
  if (cpu.sf == cpu.of) { pc = 0x11002037; continue; }
  pc = 0x11002033; continue;
 }
 0x11002033 => {
  { cpu.sub8((cpu.ecx as u8), cpu.r8(0x0u32.wrapping_add(cpu.edx))); }
  if !cpu.zf { cpu.poll(); pc = 0x1100202c; continue; }
  pc = 0x11002037; continue;
 }
 0x11002037 => {
  { cpu.sub32(cpu.eax, 0x7u32); }
  if !cpu.zf { pc = 0x11002041; continue; }
  pc = 0x1100203c; continue;
 }
 0x1100203c => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x11002072; continue;
 }
 0x11002041 => {
  { cpu.sub32(cpu.edi, 0x28u32); }
  if !cpu.zf { pc = 0x1100204a; continue; }
  pc = 0x11002046; continue;
 }
 0x11002046 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x1100205b; continue;
 }
 0x1100204a => {
  { cpu.sub32(cpu.edi, 0x50u32); }
  if !cpu.zf { pc = 0x11002056; continue; }
  pc = 0x1100204f; continue;
 }
 0x1100204f => {
  { let v: u32 = 0x1u32; cpu.edx = v; }
  pc = 0x1100205b; continue;
 }
 0x11002056 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x11002072; continue;
 }
 0x1100205b => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 3u32); cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, cpu.esi); cpu.ecx = v; }
  { let v: u32 = 0x11025150u32.wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.eax = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(1))) as i8 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  pc = 0x11002072; continue;
 }
 0x11002072 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002078(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002078); }
 let mut pc: u32 = 0x11002078;
 loop { match pc {
 0x11002078 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffe4u32); cpu.esp = v; }
  { let v: u32 = 0x1102513cu32; cpu.ebx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  { let v = 0xc0000000u32; cpu.push(v); }
  { let v = 0x11025188u32; cpu.push(v); }
  cpu.push(0x1100209b); f_11023fff(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x1102a8b0u32, v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  { let v = 0xc0000000u32; cpu.push(v); }
  { let v = 0x1102518fu32; cpu.push(v); }
  cpu.push(0x110020b9); f_11023fff(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.w32(0x1102a8acu32, v); }
  cpu.push(0x110020cc); f_11024071(cpu);
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x110020f1; continue; }
  pc = 0x110020cf; continue;
 }
 0x110020cf => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1102a8bcu32, v); }
  { let v: u8 = cpu.r8(0xcu32.wrapping_add(cpu.esp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x5u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.r8(0x4u32.wrapping_add(cpu.esp)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.r8(0x6u32.wrapping_add(cpu.esp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x7u32.wrapping_add(cpu.ebx), v); }
  pc = 0x110020f1; continue;
 }
 0x110020f1 => {
  { let v: u32 = cpu.r32(0x1102a8acu32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110020fc); f_110240cb(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { cpu.sub16(cpu.r16(0x2u32.wrapping_add(cpu.esp)), 0x2bu16); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11002113; continue; }
  pc = 0x11002107; continue;
 }
 0x11002107 => {
  { let v: u32 = 0x11u32; cpu.w32(0x1102a8b8u32, v); }
  pc = 0x1100211d; continue;
 }
 0x11002113 => {
  { let v: u32 = 0x12u32; cpu.w32(0x1102a8b8u32, v); }
  pc = 0x1100211d; continue;
 }
 0x1100211d => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.ebx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x7u32.wrapping_add(cpu.ebx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x11002130); f_11002014(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x1102a8b4u32, v); }
  { cpu.sub32(cpu.esi, cpu.r32(0x1102a8b8u32)); }
  if !cpu.zf { pc = 0x1100214f; continue; }
  pc = 0x11002143; continue;
 }
 0x11002143 => {
  { let v: u32 = 0x40u32; cpu.w32(0x1102a8b4u32, v); }
  pc = 0x11002162; continue;
 }
 0x1100214f => {
  { cpu.sub32(cpu.r32(0x1102a8b4u32), 0xffffffffu32); }
  if !cpu.zf { pc = 0x11002162; continue; }
  pc = 0x11002158; continue;
 }
 0x11002158 => {
  { let v: u32 = 0x41u32; cpu.w32(0x1102a8b4u32, v); }
  pc = 0x11002162; continue;
 }
 0x11002162 => {
  { let v: u8 = cpu.r8(0x1102a8b4u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x6u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = 0x0u8; cpu.w8(0xau32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = 0x0u8; cpu.w8(0x9u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xbu32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = 0x0u8; cpu.w8(0x1u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.ebx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8).wrapping_add(0xffu8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x2u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.r8(0x7u32.wrapping_add(cpu.ebx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8).wrapping_add(0xffu8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x3u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002198(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002198); }
 let mut pc: u32 = 0x11002198;
 loop { match pc {
 0x11002198 => {
  { let v: u32 = cpu.r32(0x1102a8b0u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110021a3); f_11023ff3(cpu);
  { let v: u32 = cpu.r32(0x1102a8acu32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110021af); f_11023ff3(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110021b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110021b0); }
 let mut pc: u32 = 0x110021b0;
 loop { match pc {
 0x110021b0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffd8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = 0x1102513cu32; cpu.esi = v; }
  { cpu.sub32(cpu.ebx, 0xffffffffu32); }
  if !cpu.zf { pc = 0x110021cc; continue; }
  pc = 0x110021c6; continue;
 }
 0x110021c6 => {
  { let v: u32 = cpu.r32(0x1102a8b4u32); cpu.ebx = v; }
  pc = 0x110021cc; continue;
 }
 0x110021cc => {
  { cpu.sub32(cpu.ebx, 0x40u32); }
  if !cpu.zf { pc = 0x110021d8; continue; }
  pc = 0x110021d1; continue;
 }
 0x110021d1 => {
  { let v: u32 = cpu.r32(0x1102a8b8u32); cpu.eax = v; }
  pc = 0x110021da; continue;
 }
 0x110021d8 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x110021da; continue;
 }
 0x110021da => {
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x11025150u32; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110021e9; continue;
 }
 0x110021e9 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1102517au32; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110021fd; continue;
 }
 0x110021fd => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x11025181u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x1100220f; continue;
 }
 0x1100220f => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) as i8 as i32 as u32; cpu.edi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); }
  if cpu.zf { pc = 0x11002220; continue; }
  pc = 0x11002217; continue;
 }
 0x11002217 => {
  { cpu.sub32(cpu.ebx, 0x41u32); }
  if !cpu.zf { pc = 0x110022cb; continue; }
  pc = 0x11002220; continue;
 }
 0x11002220 => {
  { cpu.sub32(cpu.ebx, 0x41u32); }
  if !cpu.zf { pc = 0x1100222f; continue; }
  pc = 0x11002225; continue;
 }
 0x11002225 => {
  { let v: u32 = cpu.r32(0x1102a8bcu32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11002240; continue;
 }
 0x1100222f => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edx)) as i8 as i32 as u32; cpu.edx = v; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xfffffff2u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11002240; continue;
 }
 0x11002240 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1102a8acu32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11002250); f_110241a3(cpu);
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xffffffeau32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u16 = cpu.r16(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x1102a8acu32); cpu.edx = v; }
  { let v: u16 = cpu.r16(0xfffffff2u32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0xffffffeeu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1100227e); f_110241a9(cpu);
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x110022fc; continue; }
  pc = 0x11002281; continue;
 }
 0x11002281 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1102a8acu32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11002290); f_110241a3(cpu);
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x110022fc; continue; }
  pc = 0x11002293; continue;
 }
 0x11002293 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x6u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = 0x0u8; cpu.w8(0x9u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = cpu.r8(0xfffffff2u32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x7u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = 0x0u8; cpu.w8(0xau32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x1u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8).wrapping_add(0xffu8); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x2u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = cpu.r8(0x7u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.add8((cpu.ecx as u8), 0xffu8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x3u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x1102a8b4u32, v); }
  pc = 0x110022fc; continue;
 }
 0x110022cb => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, 0x2u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x1100220f; continue; }
  pc = 0x110022d7; continue;
 }
 0x110022d7 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)).wrapping_add(0x2u32); cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 0x7u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x110021fd; continue; }
  pc = 0x110022eb; continue;
 }
 0x110022eb => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)).wrapping_add(0xeu32); cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x3u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x110021e9; continue; }
  pc = 0x110022fc; continue;
 }
 0x110022fc => {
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
pub fn f_11002304(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002304); }
 let mut pc: u32 = 0x11002304;
 loop { match pc {
 0x11002304 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, 0x1u32); cpu.eax = v; }
  if cpu.cf { pc = 0x11002319; continue; }
  pc = 0x11002312; continue;
 }
 0x11002312 => {
  if cpu.zf { pc = 0x11002327; continue; }
  pc = 0x11002314; continue;
 }
 0x11002314 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x11002337; continue; }
  pc = 0x11002317; continue;
 }
 0x11002317 => {
  pc = 0x11002345; continue;
 }
 0x11002319 => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11002345; continue;
 }
 0x11002327 => {
  { let v: u32 = 0x64u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11002345; continue;
 }
 0x11002337 => {
  { let v: u32 = 0x19u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11002345; continue;
 }
 0x11002345 => {
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0xfffffff5u32; cpu.push(v); }
  cpu.push(0x11002350); f_11024101(cpu);
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11002356); f_11024191(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1100235c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100235c); }
 let mut pc: u32 = 0x1100235c;
 loop { match pc {
 0x1100235c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1100236b); f_11002f40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = 0x5u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11002377); f_110181bc(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1100238f; continue; }
  pc = 0x1100237e; continue;
 }
 0x1100237e => {
  { let v: u32 = 0x8u32; cpu.w32(0x11028340u32, v); }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1100244e; continue;
 }
 0x1100238f => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  { let a = cpu.edi; let b = cpu.esi; { let v: u32 = b; cpu.edi = v; } { let v: u32 = a; cpu.esi = v; } }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0xffffffffu32); cpu.esi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110023dd; continue; }
  pc = 0x110023bb; continue;
 }
 0x110023bb => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.esi.wrapping_mul(1))), 0x3au8); }
  if cpu.zf { pc = 0x110023dd; continue; }
  pc = 0x110023c1; continue;
 }
 0x110023c1 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.esi.wrapping_mul(1))), 0x5cu8); }
  if cpu.zf { pc = 0x110023dd; continue; }
  pc = 0x110023c7; continue;
 }
 0x110023c7 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.esi.wrapping_mul(1))), 0x2fu8); }
  if cpu.zf { pc = 0x110023dd; continue; }
  pc = 0x110023cd; continue;
 }
 0x110023cd => {
  { let v = 0x11025198u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110023d8); f_11002e80(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110023eb; continue;
 }
 0x110023dd => {
  { let v = 0x1102519du32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110023e8); f_11002e80(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x110023eb; continue;
 }
 0x110023eb => {
  { let v = 0x150u32; cpu.push(v); }
  cpu.push(0x110023f5); f_110181bc(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11002411; continue; }
  pc = 0x110023fc; continue;
 }
 0x110023fc => {
  { let v: u32 = 0x8u32; cpu.w32(0x11028340u32, v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100240c); f_110180b4(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1100244e; continue;
 }
 0x11002411 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100241b); f_11024053(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x11002439; continue; }
  pc = 0x11002422; continue;
 }
 0x11002422 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11002428); f_110180b4(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1100242f); f_110180b4(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.push(0x11002435); f_11009c10(cpu);
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1100244e; continue;
 }
 0x11002439 => {
  { let v: u32 = 0x1u32; cpu.w32(0xcu32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = 0xddaau32; cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x1100244e; continue;
 }
 0x1100244e => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002454(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002454); }
 let mut pc: u32 = 0x11002454;
 loop { match pc {
 0x11002454 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), 0xddaau32); }
  if !cpu.zf { pc = 0x1100248a; continue; }
  pc = 0x11002465; continue;
 }
 0x11002465 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1100246d); f_1102404d(cpu);
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1100247a); f_11024053(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x1100248a; continue; }
  pc = 0x11002481; continue;
 }
 0x11002481 => {
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0x1u32; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  pc = 0x1100248a; continue;
 }
 0x1100248a => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002490(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002490); }
 let mut pc: u32 = 0x11002490;
 loop { match pc {
 0x11002490 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), 0xddaau32); }
  if cpu.zf { pc = 0x110024af; continue; }
  pc = 0x110024a0; continue;
 }
 0x110024a0 => {
  { let v: u32 = 0x6u32; cpu.w32(0x11028340u32, v); }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110024af => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebx)), 0x0u32); }
  if !cpu.zf { pc = 0x110024c9; continue; }
  pc = 0x110024b5; continue;
 }
 0x110024b5 => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebx); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110024c1); f_11024059(cpu);
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110024ce; continue; }
  pc = 0x110024c4; continue;
 }
 0x110024c4 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110024c9 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  pc = 0x110024ce; continue;
 }
 0x110024ce => {
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, 0x2cu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110024d8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110024d8); }
 let mut pc: u32 = 0x110024d8;
 loop { match pc {
 0x110024d8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x110024ec; continue; }
  pc = 0x110024e3; continue;
 }
 0x110024e3 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), 0xddaau32); }
  if cpu.zf { pc = 0x110024fc; continue; }
  pc = 0x110024ec; continue;
 }
 0x110024ec => {
  { let v: u32 = 0x6u32; cpu.w32(0x11028340u32, v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110024fc => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11002509); f_1102404d(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11002512); f_110180b4(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11002519); f_110180b4(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002520(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002520); }
 let mut pc: u32 = 0x11002520;
 loop { match pc {
 0x11002520 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffe4u32); cpu.esp = v; }
  { cpu.sub8(cpu.r8(0x1102552cu32), 0x0u8); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.edi = v; }
  if cpu.zf { pc = 0x1100254a; continue; }
  pc = 0x11002534; continue;
 }
 0x11002534 => {
  { let v: u8 = 0x0u8; cpu.w8(0x1102552cu32, v); }
  { let v: u8 = cpu.r8(0x1102552du32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0xffu32; cpu.eax = v; }
  pc = 0x1100265b; continue;
 }
 0x1100254a => {
  { let v: u32 = cpu.r32(0x110251a4u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x11002567; continue; }
  pc = 0x11002554; continue;
 }
 0x11002554 => {
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = 0xffffffffu32; cpu.w32(0x110251a4u32, v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x1100265b; continue;
 }
 0x11002567 => {
  { let v = 0xfffffff6u32; cpu.push(v); }
  cpu.push(0x1100256e); f_11024101(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1100257b); f_1102406b(cpu);
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x11002586; continue; }
  pc = 0x1100257e; continue;
 }
 0x1100257e => {
  { let v: u32 = cpu.eax | 0xffffffffu32; cpu.eax = v; }
  pc = 0x1100265b; continue;
 }
 0x11002586 => {
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.esp)), 0x7u8); }
  if cpu.zf { pc = 0x110025a6; continue; }
  pc = 0x1100258d; continue;
 }
 0x1100258d => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v: u32 = cpu.edx & 0xfffffff8u32; cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1100259b); f_1102419d(cpu);
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110025a6; continue; }
  pc = 0x1100259e; continue;
 }
 0x1100259e => {
  { let v: u32 = cpu.eax | 0xffffffffu32; cpu.eax = v; }
  pc = 0x1100265b; continue;
 }
 0x110025a6 => {
  { let v = cpu.esp; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110025b0); f_11024161(cpu);
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110025bb; continue; }
  pc = 0x110025b3; continue;
 }
 0x110025b3 => {
  { let v: u32 = cpu.ebx | 0xffffffffu32; cpu.ebx = v; }
  pc = 0x1100263f; continue;
 }
 0x110025bb => {
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.edi)), 0x1u16); }
  if !cpu.zf { cpu.poll(); pc = 0x110025a6; continue; }
  pc = 0x110025c1; continue;
 }
 0x110025c1 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.edi)), 0x0u32); }
  if cpu.zf { cpu.poll(); pc = 0x110025a6; continue; }
  pc = 0x110025c7; continue;
 }
 0x110025c7 => {
  { let v: u32 = cpu.r16(0xau32.wrapping_add(cpu.edi)) as u32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  { let v: u32 = 0x110251a8u32; cpu.eax = v; }
  pc = 0x110025d8; continue;
 }
 0x110025d5 => {
  { let v: u32 = cpu.eax.wrapping_add(0xau32); cpu.eax = v; }
  pc = 0x110025d8; continue;
 }
 0x110025d8 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u32 = (cpu.edx as u16) as i16 as i32 as u32; cpu.ebp = v; }
  { cpu.sub32(cpu.ecx, cpu.ebp); }
  if cpu.zf { pc = 0x110025e8; continue; }
  pc = 0x110025e2; continue;
 }
 0x110025e2 => {
  { cpu.sub16((cpu.edx as u16), 0xffffu16); }
  if !cpu.zf { cpu.poll(); pc = 0x110025d5; continue; }
  pc = 0x110025e8; continue;
 }
 0x110025e8 => {
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.eax)), 0xffffu16); }
  if cpu.zf { cpu.poll(); pc = 0x110025a6; continue; }
  pc = 0x110025ee; continue;
 }
 0x110025ee => {
  { cpu.and8((cpu.ebx as u8), 0x3u8); }
  if cpu.zf { pc = 0x110025f9; continue; }
  pc = 0x110025f3; continue;
 }
 0x110025f3 => {
  { let v: u32 = cpu.r16(0x8u32.wrapping_add(cpu.eax)) as i16 as i32 as u32; cpu.ebx = v; }
  pc = 0x11002623; continue;
 }
 0x110025f9 => {
  { cpu.and8((cpu.ebx as u8), 0xcu8); }
  if cpu.zf { pc = 0x11002604; continue; }
  pc = 0x110025fe; continue;
 }
 0x110025fe => {
  { let v: u32 = cpu.r16(0x6u32.wrapping_add(cpu.eax)) as i16 as i32 as u32; cpu.ebx = v; }
  pc = 0x11002623; continue;
 }
 0x11002604 => {
  { cpu.and8((cpu.ebx as u8), 0x10u8); }
  if cpu.zf { pc = 0x1100260f; continue; }
  pc = 0x11002609; continue;
 }
 0x11002609 => {
  { let v: u32 = cpu.r16(0x4u32.wrapping_add(cpu.eax)) as i16 as i32 as u32; cpu.ebx = v; }
  pc = 0x11002623; continue;
 }
 0x1100260f => {
  { cpu.sub32(cpu.ecx, 0x41u32); }
  if (cpu.sf != cpu.of) { pc = 0x1100261f; continue; }
  pc = 0x11002614; continue;
 }
 0x11002614 => {
  { cpu.sub32(cpu.ecx, 0x5au32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1100261f; continue; }
  pc = 0x11002619; continue;
 }
 0x11002619 => {
  { let v: u32 = cpu.r8(0xeu32.wrapping_add(cpu.edi)) as i8 as i32 as u32; cpu.ebx = v; }
  pc = 0x11002623; continue;
 }
 0x1100261f => {
  { let v: u32 = cpu.r16(0x2u32.wrapping_add(cpu.eax)) as i16 as i32 as u32; cpu.ebx = v; }
  pc = 0x11002623; continue;
 }
 0x11002623 => {
  { cpu.sub32(cpu.ebx, 0xffffffffu32); }
  if cpu.zf { cpu.poll(); pc = 0x110025a6; continue; }
  pc = 0x1100262c; continue;
 }
 0x1100262c => {
  { cpu.and8(((cpu.ebx >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x1100263f; continue; }
  pc = 0x11002631; continue;
 }
 0x11002631 => {
  { let v: u32 = cpu.ebx & 0xffu32; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x110251a4u32, v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x1100263f; continue;
 }
 0x1100263f => {
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.esp)), 0x7u8); }
  if cpu.zf { pc = 0x11002659; continue; }
  pc = 0x11002646; continue;
 }
 0x11002646 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11002651); f_1102419d(cpu);
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x11002659; continue; }
  pc = 0x11002654; continue;
 }
 0x11002654 => {
  { let v: u32 = cpu.eax | 0xffffffffu32; cpu.eax = v; }
  pc = 0x1100265b; continue;
 }
 0x11002659 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x1100265b; continue;
 }
 0x1100265b => {
  { let v: u32 = cpu.add32(cpu.esp, 0x1cu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002664(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002664); }
 let mut pc: u32 = 0x11002664;
 loop { match pc {
 0x11002664 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.sub8(cpu.r8(0x1102552cu32), 0x0u8); }
  if cpu.zf { pc = 0x11002675; continue; }
  pc = 0x11002670; continue;
 }
 0x11002670 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11002675 => {
  { let v: u8 = 0x1u8; cpu.w8(0x1102552cu32, v); }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x1102552du32, v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0xffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002690(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002690); }
 let mut pc: u32 = 0x11002690;
 loop { match pc {
 0x11002690 => {
  { let v = cpu.ebx; cpu.push(v); }
  { cpu.sub8(cpu.r8(0x1102552cu32), 0x0u8); }
  if cpu.zf { pc = 0x110026a3; continue; }
  pc = 0x1100269a; continue;
 }
 0x1100269a => {
  cpu.push(0x1100269f); f_11002520(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x110026b1; continue;
 }
 0x110026a3 => {
  cpu.push(0x110026a8); f_11002520(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110026b0); f_11001d40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x110026b1; continue;
 }
 0x110026b1 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110026b8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110026b8); }
 let mut pc: u32 = 0x110026b8;
 loop { match pc {
 0x110026b8 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { cpu.sub8(cpu.r8(0x1102552cu32), 0x0u8); }
  if cpu.zf { pc = 0x110026cf; continue; }
  pc = 0x110026c5; continue;
 }
 0x110026c5 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x11002757; continue;
 }
 0x110026cf => {
  { cpu.sub32(cpu.r32(0x110251a4u32), 0xffffffffu32); }
  if cpu.zf { pc = 0x110026df; continue; }
  pc = 0x110026d8; continue;
 }
 0x110026d8 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x11002757; continue;
 }
 0x110026df => {
  { let v = 0xfffffff6u32; cpu.push(v); }
  cpu.push(0x110026e6); f_11024101(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110026f3); f_110240ef(cpu);
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.esp)), 0x0u32); }
  if cpu.zf { pc = 0x11002701; continue; }
  pc = 0x110026fa; continue;
 }
 0x110026fa => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.esp)), 0x14u32); }
  if (cpu.cf || cpu.zf) { pc = 0x11002705; continue; }
  pc = 0x11002701; continue;
 }
 0x11002701 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11002757; continue;
 }
 0x11002705 => {
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x1102a8c0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11002716); f_11024155(cpu);
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x1102a8c0u32; cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x4u32.wrapping_add(cpu.esp))); }
  if !cpu.cf { pc = 0x11002755; continue; }
  pc = 0x11002723; continue;
 }
 0x11002723 => {
  { cpu.and8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x1u8); }
  if cpu.zf { pc = 0x1100274b; continue; }
  pc = 0x11002728; continue;
 }
 0x11002728 => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.eax)), 0x0u32); }
  if cpu.zf { pc = 0x1100274b; continue; }
  pc = 0x1100272e; continue;
 }
 0x1100272e => {
  { let v: u16 = cpu.r16(0xau32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.edx as u16), 0x10u16); }
  if cpu.zf { pc = 0x1100274b; continue; }
  pc = 0x11002738; continue;
 }
 0x11002738 => {
  { cpu.sub16((cpu.edx as u16), 0x11u16); }
  if cpu.zf { pc = 0x1100274b; continue; }
  pc = 0x1100273e; continue;
 }
 0x1100273e => {
  { cpu.sub16((cpu.edx as u16), 0x12u16); }
  if cpu.zf { pc = 0x1100274b; continue; }
  pc = 0x11002744; continue;
 }
 0x11002744 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x11002757; continue;
 }
 0x1100274b => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x14u32); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x4u32.wrapping_add(cpu.esp))); }
  if cpu.cf { cpu.poll(); pc = 0x11002723; continue; }
  pc = 0x11002755; continue;
 }
 0x11002755 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11002757; continue;
 }
 0x11002757 => {
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1100275c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100275c); }
 let mut pc: u32 = 0x1100275c;
 loop { match pc {
 0x1100275c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u16 = cpu.r16(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = cpu.r16(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0xfffffffeu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1102a8acu32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1100277f); f_11024197(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002784(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002784); }
 let mut pc: u32 = 0x11002784;
 loop { match pc {
 0x11002784 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffe8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110027a2); f_11001d88(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110027ce; continue; }
  pc = 0x110027a9; continue;
 }
 0x110027a9 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0x1cu32.wrapping_add(cpu.ebp))); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.r32(0x18u32.wrapping_add(cpu.ebp))); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110027c7); f_11001d88(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110027d2; continue; }
  pc = 0x110027ce; continue;
 }
 0x110027ce => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11002845; continue;
 }
 0x110027d2 => {
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0xfffffffau32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = cpu.r16(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.edi as u16).wrapping_sub((cpu.ebx as u16)); cpu.edi = (cpu.edi & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0xfffffffeu32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = cpu.r16(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = cpu.r16(0x1cu32.wrapping_add(cpu.ebp)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0xffffffeeu32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0xfffffff2u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.edi as u16).wrapping_add(cpu.r16(0xfffffff0u32.wrapping_add(cpu.ebp))); cpu.edi = (cpu.edi & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.edi as u16); cpu.w16(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = cpu.r16(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.ecx as u16).wrapping_sub((cpu.esi as u16)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u16 = cpu.add16((cpu.ecx as u16), cpu.r16(0xfffffff2u32.wrapping_add(cpu.ebp))); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0xfffffff6u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1102a8acu32); cpu.edx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11002840); f_11024185(cpu);
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x11002845; continue;
 }
 0x11002845 => {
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
pub fn f_1100284c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100284c); }
 let mut pc: u32 = 0x1100284c;
 loop { match pc {
 0x1100284c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff0u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x11025140u32); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = 0x20u8; cpu.w8(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xfffffffeu32.wrapping_add(cpu.ebp), v); }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if !cpu.zf { pc = 0x11002878; continue; }
  pc = 0x11002872; continue;
 }
 0x11002872 => {
  { let v: u8 = cpu.r8(0x18u32.wrapping_add(cpu.ebp)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8).wrapping_sub((cpu.eax as u8)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  pc = 0x11002878; continue;
 }
 0x11002878 => {
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.esi & 0xffu32; cpu.esi = v; }
  { let v: u8 = (cpu.eax as u8); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u16 = (cpu.esi as u16); cpu.w16(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xfffffff6u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r8(0x14u32.wrapping_add(cpu.ebp)) as u32; cpu.edi = v; }
  { let v: u16 = (cpu.edi as u16); cpu.w16(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r8(0x18u32.wrapping_add(cpu.ebp)) as u32; cpu.edi = v; }
  { let v: u16 = (cpu.edi as u16); cpu.w16(0xfffffffau32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.esi as u16); cpu.w16(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub8(cpu.r8(0x8u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if !cpu.zf { pc = 0x110028b3; continue; }
  pc = 0x110028a6; continue;
 }
 0x110028a6 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = (cpu.edx as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u16 = cpu.sub16((cpu.ebx as u16), (cpu.eax as u16)); cpu.ebx = (cpu.ebx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xfffffff2u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110028c0; continue;
 }
 0x110028b3 => {
  { let v: u32 = cpu.edx & 0xffu32; cpu.edx = v; }
  { let v: u16 = cpu.add16((cpu.ebx as u16), (cpu.edx as u16)); cpu.ebx = (cpu.ebx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xfffffff2u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110028c0; continue;
 }
 0x110028c0 => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1102a8acu32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110028db); f_11024185(cpu);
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
pub fn f_110028e4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110028e4); }
 let mut pc: u32 = 0x110028e4;
 loop { match pc {
 0x110028e4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffeb0u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x11002995; continue; }
  pc = 0x110028fe; continue;
 }
 0x110028fe => {
  { cpu.sub32(cpu.edi, 0x50u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1100290a; continue; }
  pc = 0x11002903; continue;
 }
 0x11002903 => {
  { let v: u32 = 0x50u32; cpu.esi = v; }
  pc = 0x1100290c; continue;
 }
 0x1100290a => {
  { let v: u32 = cpu.edi; cpu.esi = v; }
  pc = 0x1100290c; continue;
 }
 0x1100290c => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = 0xfffffeb0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1100292d; continue; }
  pc = 0x11002918; continue;
 }
 0x11002918 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x2u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (!cpu.zf && cpu.sf == cpu.of) { cpu.poll(); pc = 0x11002918; continue; }
  pc = 0x1100292d; continue;
 }
 0x1100292d => {
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = 0x1u16; cpu.w16(0xfffffffeu32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = 0x0u16; cpu.w16(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = 0x0u16; cpu.w16(0xfffffffau32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = cpu.r16(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = cpu.r16(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0xfffffff6u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0xfffffff2u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x1102a8acu32); cpu.ecx = v; }
  { let v: u16 = cpu.add16((cpu.eax as u16), (cpu.edx as u16)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0xfffffeb0u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11002983); f_11024233(cpu);
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x11002995; continue; }
  pc = 0x11002986; continue;
 }
 0x11002986 => {
  { let v: u32 = cpu.ebx.wrapping_add(cpu.esi); cpu.ebx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)).wrapping_add(cpu.esi); cpu.w32(0x8u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { cpu.poll(); pc = 0x110028fe; continue; }
  pc = 0x11002995; continue;
 }
 0x11002995 => {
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
pub fn f_1100299c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100299c); }
 let mut pc: u32 = 0x1100299c;
 loop { match pc {
 0x1100299c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffeb0u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x11002a4b; continue; }
  pc = 0x110029b6; continue;
 }
 0x110029b6 => {
  { cpu.sub32(cpu.edi, 0x50u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110029c2; continue; }
  pc = 0x110029bb; continue;
 }
 0x110029bb => {
  { let v: u32 = 0x50u32; cpu.esi = v; }
  pc = 0x110029c4; continue;
 }
 0x110029c2 => {
  { let v: u32 = cpu.edi; cpu.esi = v; }
  pc = 0x110029c4; continue;
 }
 0x110029c4 => {
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = 0x1u16; cpu.w16(0xfffffffeu32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = 0x0u16; cpu.w16(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = 0x0u16; cpu.w16(0xfffffffau32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = cpu.r16(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = cpu.r16(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0xfffffff6u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0xfffffff2u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x1102a8acu32); cpu.ecx = v; }
  { let v: u16 = cpu.add16((cpu.eax as u16), (cpu.edx as u16)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0xfffffeb0u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11002a1a); f_11024167(cpu);
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x11002a4b; continue; }
  pc = 0x11002a1d; continue;
 }
 0x11002a1d => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = 0xfffffeb0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11002a3c; continue; }
  pc = 0x11002a29; continue;
 }
 0x11002a29 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.esi, cpu.edx); }
  if (!cpu.zf && cpu.sf == cpu.of) { cpu.poll(); pc = 0x11002a29; continue; }
  pc = 0x11002a3c; continue;
 }
 0x11002a3c => {
  { let v: u32 = cpu.ebx.wrapping_add(cpu.esi); cpu.ebx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)).wrapping_add(cpu.esi); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { cpu.poll(); pc = 0x110029b6; continue; }
  pc = 0x11002a4b; continue;
 }
 0x11002a4b => {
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
pub fn f_11002acc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002acc); }
 let mut pc: u32 = 0x11002acc;
 loop { match pc {
 0x11002acc => {
  { let v: u32 = cpu.esp.wrapping_add(0xffffffe8u32); cpu.esp = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1102a8acu32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11002adb); f_11024071(cpu);
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x11002ae5; continue; }
  pc = 0x11002ade; continue;
 }
 0x11002ade => {
  { let v: u32 = cpu.r16(0x4u32.wrapping_add(cpu.esp)) as i16 as i32 as u32; cpu.eax = v; }
  pc = 0x11002ae7; continue;
 }
 0x11002ae5 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x11002ae7; continue;
 }
 0x11002ae7 => {
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002aec(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002aec); }
 let mut pc: u32 = 0x11002aec;
 loop { match pc {
 0x11002aec => {
  { let v: u32 = cpu.esp.wrapping_add(0xffffffe8u32); cpu.esp = v; }
  { let v = cpu.esp; cpu.push(v); }
  { let v: u32 = cpu.r32(0x1102a8acu32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11002afb); f_11024071(cpu);
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x11002b05; continue; }
  pc = 0x11002afe; continue;
 }
 0x11002afe => {
  { let v: u32 = cpu.r16(0x6u32.wrapping_add(cpu.esp)) as i16 as i32 as u32; cpu.eax = v; }
  pc = 0x11002b07; continue;
 }
 0x11002b05 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x11002b07; continue;
 }
 0x11002b07 => {
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002b0c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002b0c); }
 let mut pc: u32 = 0x11002b0c;
 loop { match pc {
 0x11002b0c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  if cpu.ecx == 0 { pc = 0x11002b26; continue; }
  pc = 0x11002b18; continue;
 }
 0x11002b18 => {
  { let v: u8 = cpu.r8(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.df = false; }
  { cpu.scas(1, 2); }
  if !cpu.zf { pc = 0x11002b26; continue; }
  pc = 0x11002b20; continue;
 }
 0x11002b20 => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.edi); cpu.eax = v; }
  pc = 0x11002b23; continue;
 }
 0x11002b23 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11002b26 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.poll(); pc = 0x11002b23; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002b2c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002b2c); }
 let mut pc: u32 = 0x11002b2c;
 loop { match pc {
 0x11002b2c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 1u32); cpu.ecx = v; }
  { cpu.df = false; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002b50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002b50); }
 let mut pc: u32 = 0x11002b50;
 loop { match pc {
 0x11002b50 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { cpu.sub32(cpu.edi, cpu.esi); }
  if cpu.cf { pc = 0x11002b85; continue; }
  pc = 0x11002b64; continue;
 }
 0x11002b64 => {
  if cpu.zf { pc = 0x11002b93; continue; }
  pc = 0x11002b66; continue;
 }
 0x11002b66 => {
  { cpu.df = true; }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(1)); cpu.esi = v; }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.edi).wrapping_add(cpu.ecx.wrapping_mul(1)); cpu.edi = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v: u32 = cpu.esi.wrapping_sub(0x3u32); cpu.esi = v; }
  { let v: u32 = cpu.sub32(cpu.edi, 0x3u32); cpu.edi = v; }
  { cpu.movs(4, true); }
  { cpu.df = false; }
  pc = 0x11002b93; continue;
 }
 0x11002b85 => {
  { cpu.df = false; }
  { let v: u32 = cpu.shr32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 1u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  pc = 0x11002b93; continue;
 }
 0x11002b93 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002b9c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002b9c); }
 let mut pc: u32 = 0x11002b9c;
 loop { match pc {
 0x11002b9c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u8 = cpu.r8(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u16 = (cpu.eax as u16); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u16 = (cpu.edx as u16); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 1u32); cpu.ecx = v; }
  { cpu.df = false; }
  { cpu.stos(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.stos(1, true); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002be1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002be1); }
 let mut pc: u32 = 0x11002be1;
 loop { match pc {
 0x11002be1 => {
  { let v: u32 = cpu.sbb32(cpu.ebp, cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(1)))); cpu.ebp = v; }
  { let v: u32 = cpu.adc32(cpu.ecx, cpu.esi); cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.eax))); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.edi, cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.eax))); cpu.eax = v; }
  { let v: u32 = cpu.adc32(cpu.r32(0x8a11002cu32), cpu.ecx); cpu.w32(0x8a11002cu32, v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)).wrapping_add(cpu.ecx); cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.shl8(cpu.r8(0xffffff88u32.wrapping_add(cpu.ecx)), 2u32); cpu.w8(0xffffff88u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x1u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x1u32); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x11002c58; continue; }
  pc = 0x11002c05; continue;
 }
 0x11002c05 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x1u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x1u32); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x11002c58; continue; }
  pc = 0x11002c13; continue;
 }
 0x11002c13 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x1u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x1u32); cpu.edx = v; }
  pc = 0x11002c1b; continue;
 }
 0x11002c1b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x11002c58; continue; }
  pc = 0x11002c21; continue;
 }
 0x11002c21 => {
  { let v: u8 = cpu.or8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  if cpu.zf { pc = 0x11002c50; continue; }
  pc = 0x11002c25; continue;
 }
 0x11002c25 => {
  { cpu.and32(cpu.eax, 0xff0000u32); }
  if cpu.zf { pc = 0x11002c44; continue; }
  pc = 0x11002c2c; continue;
 }
 0x11002c2c => {
  { cpu.and32(cpu.eax, 0xff000000u32); }
  if cpu.zf { pc = 0x11002c3d; continue; }
  pc = 0x11002c33; continue;
 }
 0x11002c33 => {
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  cpu.poll(); pc = 0x11002c1b; continue;
 }
 0x11002c3d => {
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x3u32.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11002c44 => {
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = 0x0u8; cpu.w8(0x2u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x2u32.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11002c50 => {
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x1u32.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11002c58 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002bf1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002bf1); }
 let mut pc: u32 = 0x11002bf1;
 loop { match pc {
 0x11002bf1 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x11002c58; continue; }
  pc = 0x11002bf7; continue;
 }
 0x11002bf7 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x1u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x1u32); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x11002c58; continue; }
  pc = 0x11002c05; continue;
 }
 0x11002c05 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x1u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x1u32); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x11002c58; continue; }
  pc = 0x11002c13; continue;
 }
 0x11002c13 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x1u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x1u32); cpu.edx = v; }
  pc = 0x11002c1b; continue;
 }
 0x11002c1b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x11002c58; continue; }
  pc = 0x11002c21; continue;
 }
 0x11002c21 => {
  { let v: u8 = cpu.or8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  if cpu.zf { pc = 0x11002c50; continue; }
  pc = 0x11002c25; continue;
 }
 0x11002c25 => {
  { cpu.and32(cpu.eax, 0xff0000u32); }
  if cpu.zf { pc = 0x11002c44; continue; }
  pc = 0x11002c2c; continue;
 }
 0x11002c2c => {
  { cpu.and32(cpu.eax, 0xff000000u32); }
  if cpu.zf { pc = 0x11002c3d; continue; }
  pc = 0x11002c33; continue;
 }
 0x11002c33 => {
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  cpu.poll(); pc = 0x11002c1b; continue;
 }
 0x11002c3d => {
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x3u32.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11002c44 => {
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = 0x0u8; cpu.w8(0x2u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x2u32.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11002c50 => {
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = 0x1u32.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11002c58 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002c81(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002c81); }
 let mut pc: u32 = 0x11002c81;
 loop { match pc {
 0x11002c81 => {
  { let v: u32 = 0x9111002cu32; cpu.ebx = v; }
  { let v: u8 = cpu.sub8((cpu.eax as u8), 0x0u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.adc32(cpu.r32(0xad11002cu32.wrapping_add(cpu.edi)), cpu.ebx); cpu.w32(0xad11002cu32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.sub8((cpu.eax as u8), 0x0u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.adc32(cpu.r32(0x74c00a01u32.wrapping_add(cpu.edx)), cpu.ecx); cpu.w32(0x74c00a01u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x1u32); cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x1u32); cpu.edi = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x11002cfb; continue; }
  pc = 0x11002ca5; continue;
 }
 0x11002ca5 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x1u32); cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x1u32); cpu.edi = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x11002cfb; continue; }
  pc = 0x11002cb3; continue;
 }
 0x11002cb3 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x1u32); cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x1u32); cpu.edi = v; }
  pc = 0x11002cbb; continue;
 }
 0x11002cbb => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x11002cfb; continue; }
  pc = 0x11002cc1; continue;
 }
 0x11002cc1 => {
  { let v: u8 = cpu.or8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  if cpu.zf { pc = 0x11002cf2; continue; }
  pc = 0x11002cc5; continue;
 }
 0x11002cc5 => {
  { cpu.and32(cpu.eax, 0xff0000u32); }
  if cpu.zf { pc = 0x11002ce5; continue; }
  pc = 0x11002ccc; continue;
 }
 0x11002ccc => {
  { cpu.and32(cpu.eax, 0xff000000u32); }
  if cpu.zf { pc = 0x11002cdd; continue; }
  pc = 0x11002cd3; continue;
 }
 0x11002cd3 => {
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  cpu.poll(); pc = 0x11002cbb; continue;
 }
 0x11002cdd => {
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11002ce5 => {
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = 0x0u8; cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11002cf2 => {
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11002cfb => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002c91(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002c91); }
 let mut pc: u32 = 0x11002c91;
 loop { match pc {
 0x11002c91 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x11002cfb; continue; }
  pc = 0x11002c97; continue;
 }
 0x11002c97 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x1u32); cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x1u32); cpu.edi = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x11002cfb; continue; }
  pc = 0x11002ca5; continue;
 }
 0x11002ca5 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x1u32); cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x1u32); cpu.edi = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x11002cfb; continue; }
  pc = 0x11002cb3; continue;
 }
 0x11002cb3 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x1u32); cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x1u32); cpu.edi = v; }
  pc = 0x11002cbb; continue;
 }
 0x11002cbb => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x11002cfb; continue; }
  pc = 0x11002cc1; continue;
 }
 0x11002cc1 => {
  { let v: u8 = cpu.or8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  if cpu.zf { pc = 0x11002cf2; continue; }
  pc = 0x11002cc5; continue;
 }
 0x11002cc5 => {
  { cpu.and32(cpu.eax, 0xff0000u32); }
  if cpu.zf { pc = 0x11002ce5; continue; }
  pc = 0x11002ccc; continue;
 }
 0x11002ccc => {
  { cpu.and32(cpu.eax, 0xff000000u32); }
  if cpu.zf { pc = 0x11002cdd; continue; }
  pc = 0x11002cd3; continue;
 }
 0x11002cd3 => {
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_add(0x4u32); cpu.edi = v; }
  cpu.poll(); pc = 0x11002cbb; continue;
 }
 0x11002cdd => {
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11002ce5 => {
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = 0x0u8; cpu.w8(0x2u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11002cf2 => {
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11002cfb => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002d19(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002d19); }
 let mut pc: u32 = 0x11002d19;
 loop { match pc {
 0x11002d19 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.eax.wrapping_sub(0x2d291100u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax.wrapping_sub(0x2d431100u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x11002d89; continue; }
  pc = 0x11002d2f; continue;
 }
 0x11002d2f => {
  { let v: u8 = cpu.or8((cpu.ecx as u8), (cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x11002d7a; continue; }
  pc = 0x11002d33; continue;
 }
 0x11002d33 => {
  { let v: u32 = cpu.eax.wrapping_add(0x1u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x11002d89; continue; }
  pc = 0x11002d3c; continue;
 }
 0x11002d3c => {
  { let v: u8 = cpu.or8((cpu.ecx as u8), (cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x11002d7a; continue; }
  pc = 0x11002d40; continue;
 }
 0x11002d40 => {
  { let v: u32 = cpu.eax.wrapping_add(0x1u32); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x11002d89; continue; }
  pc = 0x11002d49; continue;
 }
 0x11002d49 => {
  { let v: u8 = cpu.or8((cpu.ecx as u8), (cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x11002d7a; continue; }
  pc = 0x11002d4d; continue;
 }
 0x11002d4d => {
  { let v: u32 = cpu.eax.wrapping_add(0x1u32); cpu.eax = v; }
  pc = 0x11002d50; continue;
 }
 0x11002d50 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub8((cpu.ecx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x11002d89; continue; }
  pc = 0x11002d56; continue;
 }
 0x11002d56 => {
  { let v: u8 = cpu.or8((cpu.ecx as u8), (cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x11002d7a; continue; }
  pc = 0x11002d5a; continue;
 }
 0x11002d5a => {
  { cpu.sub8(((cpu.ecx >> 8) as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x11002d88; continue; }
  pc = 0x11002d5e; continue;
 }
 0x11002d5e => {
  { let v: u8 = cpu.or8(((cpu.ecx >> 8) as u8), ((cpu.ecx >> 8) as u8)); cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  if cpu.zf { pc = 0x11002d7a; continue; }
  pc = 0x11002d62; continue;
 }
 0x11002d62 => {
  { let v: u32 = cpu.shr32(cpu.ecx, 16u32); cpu.ecx = v; }
  { cpu.sub8((cpu.ecx as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x11002d83; continue; }
  pc = 0x11002d69; continue;
 }
 0x11002d69 => {
  { let v: u8 = cpu.or8((cpu.ecx as u8), (cpu.ecx as u8)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x11002d7a; continue; }
  pc = 0x11002d6d; continue;
 }
 0x11002d6d => {
  { cpu.sub8(((cpu.ecx >> 8) as u8), (cpu.edx as u8)); }
  if cpu.zf { pc = 0x11002d7e; continue; }
  pc = 0x11002d71; continue;
 }
 0x11002d71 => {
  { let v: u8 = cpu.or8(((cpu.ecx >> 8) as u8), ((cpu.ecx >> 8) as u8)); cpu.ecx = (cpu.ecx & 0xffff00ff) | ((v as u32) << 8); }
  if cpu.zf { pc = 0x11002d7a; continue; }
  pc = 0x11002d75; continue;
 }
 0x11002d75 => {
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  cpu.poll(); pc = 0x11002d50; continue;
 }
 0x11002d7a => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11002d7e => {
  { let v: u32 = cpu.add32(cpu.eax, 0x3u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11002d83 => {
  { let v: u32 = cpu.add32(cpu.eax, 0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11002d88 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x11002d89; continue;
 }
 0x11002d89 => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002df9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002df9); }
 let mut pc: u32 = 0x11002df9;
 loop { match pc {
 0x11002df9 => {
  { let v: u32 = cpu.ebp ^ cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ebp = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)) | cpu.ebp; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.pop(); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.eax & 0x8a11002eu32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)).wrapping_add(cpu.ecx); cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = cpu.shl8(cpu.r8(0xffffff88u32.wrapping_add(cpu.ecx)), 2u32); cpu.w8(0xffffff88u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x1u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x1u32); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x11002e70; continue; }
  pc = 0x11002e1d; continue;
 }
 0x11002e1d => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x1u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x1u32); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x11002e70; continue; }
  pc = 0x11002e2b; continue;
 }
 0x11002e2b => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x1u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x1u32); cpu.edx = v; }
  pc = 0x11002e33; continue;
 }
 0x11002e33 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x11002e70; continue; }
  pc = 0x11002e39; continue;
 }
 0x11002e39 => {
  { let v: u8 = cpu.or8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  if cpu.zf { pc = 0x11002e68; continue; }
  pc = 0x11002e3d; continue;
 }
 0x11002e3d => {
  { cpu.and32(cpu.eax, 0xff0000u32); }
  if cpu.zf { pc = 0x11002e5c; continue; }
  pc = 0x11002e44; continue;
 }
 0x11002e44 => {
  { cpu.and32(cpu.eax, 0xff000000u32); }
  if cpu.zf { pc = 0x11002e55; continue; }
  pc = 0x11002e4b; continue;
 }
 0x11002e4b => {
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  cpu.poll(); pc = 0x11002e33; continue;
 }
 0x11002e55 => {
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11002e5c => {
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = 0x0u8; cpu.w8(0x2u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11002e68 => {
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11002e70 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002e09(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002e09); }
 let mut pc: u32 = 0x11002e09;
 loop { match pc {
 0x11002e09 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x11002e70; continue; }
  pc = 0x11002e0f; continue;
 }
 0x11002e0f => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x1u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x1u32); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x11002e70; continue; }
  pc = 0x11002e1d; continue;
 }
 0x11002e1d => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x1u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x1u32); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x11002e70; continue; }
  pc = 0x11002e2b; continue;
 }
 0x11002e2b => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x1u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x1u32); cpu.edx = v; }
  pc = 0x11002e33; continue;
 }
 0x11002e33 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u8 = cpu.or8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x11002e70; continue; }
  pc = 0x11002e39; continue;
 }
 0x11002e39 => {
  { let v: u8 = cpu.or8(((cpu.eax >> 8) as u8), ((cpu.eax >> 8) as u8)); cpu.eax = (cpu.eax & 0xffff00ff) | ((v as u32) << 8); }
  if cpu.zf { pc = 0x11002e68; continue; }
  pc = 0x11002e3d; continue;
 }
 0x11002e3d => {
  { cpu.and32(cpu.eax, 0xff0000u32); }
  if cpu.zf { pc = 0x11002e5c; continue; }
  pc = 0x11002e44; continue;
 }
 0x11002e44 => {
  { cpu.and32(cpu.eax, 0xff000000u32); }
  if cpu.zf { pc = 0x11002e55; continue; }
  pc = 0x11002e4b; continue;
 }
 0x11002e4b => {
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  cpu.poll(); pc = 0x11002e33; continue;
 }
 0x11002e55 => {
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11002e5c => {
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u8 = 0x0u8; cpu.w8(0x2u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11002e68 => {
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11002e70 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002e78(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002e78); }
 let mut pc: u32 = 0x11002e78;
 loop { match pc {
 0x11002e78 => {
  f_110034d4(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002e80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002e80); }
 let mut pc: u32 = 0x11002e80;
 loop { match pc {
 0x11002e80 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = 0xffffffffu32; cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8) ^ (cpu.eax as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.df = false; }
  { cpu.scas(1, 2); }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.edi); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let a = cpu.edi; let b = cpu.esi; { let v: u32 = b; cpu.edi = v; } { let v: u32 = a; cpu.esi = v; } }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 1u32); cpu.ecx = v; }
  { cpu.df = false; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002ebc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002ebc); }
 let mut pc: u32 = 0x11002ebc;
 loop { match pc {
 0x11002ebc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = 0xffffffffu32; cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8) ^ (cpu.eax as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.df = false; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u8 = cpu.r8(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.scas(1, 2); }
  if !cpu.zf { pc = 0x11002ee0; continue; }
  pc = 0x11002eda; continue;
 }
 0x11002eda => {
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.edi); cpu.eax = v; }
  pc = 0x11002edd; continue;
 }
 0x11002edd => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11002ee0 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.poll(); pc = 0x11002edd; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002ee4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002ee4); }
 let mut pc: u32 = 0x11002ee4;
 loop { match pc {
 0x11002ee4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.cmps(1, 1); }
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.edi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002f10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002f10); }
 let mut pc: u32 = 0x11002f10;
 loop { match pc {
 0x11002f10 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = 0xffffffffu32; cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8) ^ (cpu.eax as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.df = false; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 1u32); cpu.ecx = v; }
  { cpu.df = false; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002f40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002f40); }
 let mut pc: u32 = 0x11002f40;
 loop { match pc {
 0x11002f40 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = 0xffffffffu32; cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8) ^ (cpu.eax as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.df = false; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002f5c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002f5c); }
 let mut pc: u32 = 0x11002f5c;
 loop { match pc {
 0x11002f5c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = 0xffffffffu32; cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8) ^ (cpu.eax as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.df = false; }
  { cpu.scas(1, 2); }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.edi); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let a = cpu.edi; let b = cpu.esi; { let v: u32 = b; cpu.edi = v; } { let v: u32 = a; cpu.esi = v; } }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if (cpu.cf || cpu.zf) { pc = 0x11002f8d; continue; }
  pc = 0x11002f8b; continue;
 }
 0x11002f8b => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  pc = 0x11002f8d; continue;
 }
 0x11002f8d => {
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 1u32); cpu.ecx = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 1u32); cpu.ecx = v; }
  { cpu.df = false; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u8 = cpu.xor8((cpu.eax as u8), (cpu.eax as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.stos(1, false); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002fa8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002fa8); }
 let mut pc: u32 = 0x11002fa8;
 loop { match pc {
 0x11002fa8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { cpu.df = false; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  if cpu.ecx == 0 { pc = 0x11002fd7; continue; }
  pc = 0x11002fba; continue;
 }
 0x11002fba => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8) ^ (cpu.eax as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.scas(1, 2); }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.cmps(1, 1); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.edi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.edx); cpu.eax = v; }
  pc = 0x11002fd7; continue;
 }
 0x11002fd7 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11002fdc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11002fdc); }
 let mut pc: u32 = 0x11002fdc;
 loop { match pc {
 0x11002fdc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x11003008; continue; }
  pc = 0x11002ff1; continue;
 }
 0x11002ff1 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11003013; continue;
 }
 0x11002ff5 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { cpu.sub8((cpu.ecx as u8), cpu.r8(0x0u32.wrapping_add(cpu.edx))); }
  if cpu.zf { pc = 0x11003003; continue; }
  pc = 0x11002ffb; continue;
 }
 0x11002ffb => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x11003008; continue;
 }
 0x11003003 => {
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x11003013; continue;
 }
 0x11003008 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_add(0xffffffffu32); cpu.edi = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { cpu.poll(); pc = 0x11002ff5; continue; }
  pc = 0x11003011; continue;
 }
 0x11003011 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11003013; continue;
 }
 0x11003013 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003018(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003018); }
 let mut pc: u32 = 0x11003018;
 loop { match pc {
 0x11003018 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x11003043; continue; }
  pc = 0x11003029; continue;
 }
 0x11003029 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1100302e => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ebx as u8), cpu.r8(0x0u32.wrapping_add(cpu.edx))); }
  if !cpu.zf { pc = 0x11003038; continue; }
  pc = 0x11003034; continue;
 }
 0x11003034 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  pc = 0x11003043; continue;
 }
 0x11003038 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edx)) as u32; cpu.edx = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11003043 => {
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xffffffffu32); cpu.ecx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { cpu.poll(); pc = 0x1100302e; continue; }
  pc = 0x1100304c; continue;
 }
 0x1100304c => {
  { let v: u32 = cpu.r8(0xffffffffu32.wrapping_add(cpu.eax)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.r8(0xffffffffu32.wrapping_add(cpu.edx)) as u32; cpu.edx = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1100305c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100305c); }
 let mut pc: u32 = 0x1100305c;
 loop { match pc {
 0x1100305c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  pc = 0x1100308e; continue;
 }
 0x1100306d => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11003077); f_110138f8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11003083); f_110138f8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let a = cpu.ecx; let b = cpu.eax; { let v: u32 = b; cpu.ecx = v; } { let v: u32 = a; cpu.eax = v; } }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ecx); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11003099; continue; }
  pc = 0x1100308c; continue;
 }
 0x1100308c => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x1100308e; continue;
 }
 0x1100308e => {
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = cpu.edi.wrapping_add(0xffffffffu32); cpu.edi = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { cpu.poll(); pc = 0x1100306d; continue; }
  pc = 0x11003097; continue;
 }
 0x11003097 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11003099; continue;
 }
 0x11003099 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110030a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110030a0); }
 let mut pc: u32 = 0x110030a0;
 loop { match pc {
 0x110030a0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x110030c0; continue;
 }
 0x110030af => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x110030b8; continue;
 }
 0x110030b3 => {
  { cpu.sub8((cpu.edx as u8), cpu.r8(0x0u32.wrapping_add(cpu.ecx))); }
  if cpu.zf { pc = 0x110030c5; continue; }
  pc = 0x110030b7; continue;
 }
 0x110030b7 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x110030b8; continue;
 }
 0x110030b8 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x110030b3; continue; }
  pc = 0x110030be; continue;
 }
 0x110030be => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x110030c0; continue;
 }
 0x110030c0 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 0x0u8); }
  if !cpu.zf { cpu.poll(); pc = 0x110030af; continue; }
  pc = 0x110030c5; continue;
 }
 0x110030c5 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110030cc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110030cc); }
 let mut pc: u32 = 0x110030cc;
 loop { match pc {
 0x110030cc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110030db); f_11002f40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110030e5); f_110181bc(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110030f7; continue; }
  pc = 0x110030ec; continue;
 }
 0x110030ec => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110030f4); f_11002b2c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x110030f7; continue;
 }
 0x110030f7 => {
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
pub fn f_11003100(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003100); }
 let mut pc: u32 = 0x11003100;
 loop { match pc {
 0x11003100 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x11025f18u32)); }
  if (cpu.sf == cpu.of) { pc = 0x11003121; continue; }
  pc = 0x11003114; continue;
 }
 0x11003114 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x11003121; continue; }
  pc = 0x11003118; continue;
 }
 0x11003118 => {
  { let v: u32 = cpu.r32(0x11025e54u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.edi = v; }
  pc = 0x11003126; continue;
 }
 0x11003121 => {
  { let v: u32 = 0x11025534u32; cpu.edi = v; }
  pc = 0x11003126; continue;
 }
 0x11003126 => {
  { let v: u32 = 0x1102aa50u32; cpu.ebx = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11003169; continue; }
  pc = 0x1100312f; continue;
 }
 0x1100312f => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x0u8); }
  if cpu.zf { pc = 0x11003169; continue; }
  pc = 0x11003134; continue;
 }
 0x11003134 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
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
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v = 0x11025542u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11003164); f_11002e80(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x1100316c; continue;
 }
 0x11003169 => {
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x1100316c; continue;
 }
 0x1100316c => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11003173); f_11002e80(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x11025545u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11003181); f_11002e80(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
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
pub fn f_1100318c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100318c); }
 let mut pc: u32 = 0x1100318c;
 loop { match pc {
 0x1100318c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x11028340u32); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1100319f); f_11003100(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110031a4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110031a4); }
 let mut pc: u32 = 0x110031a4;
 loop { match pc {
 0x110031a4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110031b2); f_11003100(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110031b8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110031b8); }
 let mut pc: u32 = 0x110031b8;
 loop { match pc {
 0x110031b8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  pc = 0x110031c9; continue;
 }
 0x110031c7 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x110031c9; continue;
 }
 0x110031c9 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi)) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110031d2); f_110138f8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edi)) as i8 as i32 as u32; cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110031df); f_110138f8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  { cpu.sub8((cpu.edx as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x110031ec; continue; }
  pc = 0x110031e8; continue;
 }
 0x110031e8 => {
  { cpu.and8((cpu.ebx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x110031c7; continue; }
  pc = 0x110031ec; continue;
 }
 0x110031ec => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ebx as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.edx); cpu.eax = v; }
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
pub fn f_11003200(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003200); }
 let mut pc: u32 = 0x11003200;
 loop { match pc {
 0x11003200 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11003212); f_11002f40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.r32(0x10u32.wrapping_add(cpu.ebp))); }
  if (cpu.cf || cpu.zf) { pc = 0x1100322a; continue; }
  pc = 0x1100321a; continue;
 }
 0x1100321a => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11003225); f_11002b2c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x11003248; continue;
 }
 0x1100322a => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11003232); f_11002b2c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ebx); cpu.edx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.esi); cpu.ebx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11003245); f_11002b9c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x11003248; continue;
 }
 0x11003248 => {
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
pub fn f_11003250(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003250); }
 let mut pc: u32 = 0x11003250;
 loop { match pc {
 0x11003250 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  pc = 0x11003264; continue;
 }
 0x11003261 => {
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x11003264; continue;
 }
 0x11003264 => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1100326d); f_110138f8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edi)) as i8 as i32 as u32; cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11003278); f_110138f8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if !cpu.zf { pc = 0x11003287; continue; }
  pc = 0x1100327e; continue;
 }
 0x1100327e => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ebx)), 0x0u8); }
  if cpu.zf { pc = 0x11003287; continue; }
  pc = 0x11003283; continue;
 }
 0x11003283 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { cpu.poll(); pc = 0x11003261; continue; }
  pc = 0x11003287; continue;
 }
 0x11003287 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x1100328f; continue; }
  pc = 0x1100328b; continue;
 }
 0x1100328b => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x110032a8; continue;
 }
 0x1100328f => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)) as i8 as i32 as u32; cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11003298); f_110138f8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edi)) as i8 as i32 as u32; cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110032a3); f_110138f8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.edx = v; }
  { let a = cpu.edx; let b = cpu.eax; { let v: u32 = b; cpu.edx = v; } { let v: u32 = a; cpu.eax = v; } }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.edx); cpu.eax = v; }
  pc = 0x110032a8; continue;
 }
 0x110032a8 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110032b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110032b0); }
 let mut pc: u32 = 0x110032b0;
 loop { match pc {
 0x110032b0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110032c1); f_11002f40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.cf || cpu.zf) { pc = 0x110032c8; continue; }
  pc = 0x110032c6; continue;
 }
 0x110032c6 => {
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x110032c8; continue;
 }
 0x110032c8 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110032d3); f_11002b9c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110032dc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110032dc); }
 let mut pc: u32 = 0x110032dc;
 loop { match pc {
 0x110032dc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  pc = 0x110032fd; continue;
 }
 0x110032e8 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x110032f6; continue;
 }
 0x110032ec => {
  { cpu.sub8((cpu.ecx as u8), cpu.r8(0x0u32.wrapping_add(cpu.edx))); }
  if !cpu.zf { pc = 0x110032f5; continue; }
  pc = 0x110032f0; continue;
 }
 0x110032f0 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110032f5 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x110032f6; continue;
 }
 0x110032f6 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x110032ec; continue; }
  pc = 0x110032fc; continue;
 }
 0x110032fc => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  pc = 0x110032fd; continue;
 }
 0x110032fd => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edx)), 0x0u8); }
  if !cpu.zf { cpu.poll(); pc = 0x110032e8; continue; }
  pc = 0x11003302; continue;
 }
 0x11003302 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003308(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003308); }
 let mut pc: u32 = 0x11003308;
 loop { match pc {
 0x11003308 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11003319); f_11002f40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ebx); cpu.eax = v; }
  pc = 0x11003327; continue;
 }
 0x1100331e => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if !cpu.zf { pc = 0x11003326; continue; }
  pc = 0x11003322; continue;
 }
 0x11003322 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1100332d; continue;
 }
 0x11003326 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  pc = 0x11003327; continue;
 }
 0x11003327 => {
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { cpu.sub8((cpu.edx as u8), cpu.r8(0x0u32.wrapping_add(cpu.eax))); }
  if !cpu.zf { cpu.poll(); pc = 0x1100331e; continue; }
  pc = 0x1100332d; continue;
 }
 0x1100332d => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003334(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003334); }
 let mut pc: u32 = 0x11003334;
 loop { match pc {
 0x11003334 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x0u8); }
  if !cpu.zf { pc = 0x11003345; continue; }
  pc = 0x11003341; continue;
 }
 0x11003341 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x1100336f; continue;
 }
 0x11003345 => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x1100334b); f_11002f40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if !cpu.cf { pc = 0x1100336d; continue; }
  pc = 0x11003355; continue;
 }
 0x11003355 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ecx as u8), cpu.r8(0x0u32.wrapping_add(cpu.edx))); }
  if !cpu.zf { pc = 0x1100335f; continue; }
  pc = 0x1100335b; continue;
 }
 0x1100335b => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  pc = 0x11003369; continue;
 }
 0x1100335f => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  pc = 0x11003369; continue;
 }
 0x11003369 => {
  { cpu.sub32(cpu.edx, cpu.eax); }
  if cpu.cf { cpu.poll(); pc = 0x11003355; continue; }
  pc = 0x1100336d; continue;
 }
 0x1100336d => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x1100336f; continue;
 }
 0x1100336f => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003374(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003374); }
 let mut pc: u32 = 0x11003374;
 loop { match pc {
 0x11003374 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11003381); f_11002f40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100338d); f_11002b9c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003398(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003398); }
 let mut pc: u32 = 0x11003398;
 loop { match pc {
 0x11003398 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x110033bd; continue;
 }
 0x110033a7 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x110033b0; continue;
 }
 0x110033ab => {
  { cpu.sub8((cpu.edx as u8), cpu.r8(0x0u32.wrapping_add(cpu.ecx))); }
  if cpu.zf { pc = 0x110033b6; continue; }
  pc = 0x110033af; continue;
 }
 0x110033af => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x110033b0; continue;
 }
 0x110033b0 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.edx as u8), (cpu.edx as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x110033ab; continue; }
  pc = 0x110033b6; continue;
 }
 0x110033b6 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x110033c2; continue; }
  pc = 0x110033bb; continue;
 }
 0x110033bb => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x110033bd; continue;
 }
 0x110033bd => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), 0x0u8); }
  if !cpu.zf { cpu.poll(); pc = 0x110033a7; continue; }
  pc = 0x110033c2; continue;
 }
 0x110033c2 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110033c8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110033c8); }
 let mut pc: u32 = 0x110033c8;
 loop { match pc {
 0x110033c8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110033da); f_11002f40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110033e6); f_11002f40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x110033f5; continue; }
  pc = 0x110033f0; continue;
 }
 0x110033f0 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x11003463; continue;
 }
 0x110033f5 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x110033fd; continue; }
  pc = 0x110033f9; continue;
 }
 0x110033f9 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11003463; continue;
 }
 0x110033fd => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x110033ff; continue;
 }
 0x110033ff => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  pc = 0x11003408; continue;
 }
 0x11003406 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  pc = 0x11003408; continue;
 }
 0x11003408 => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11003415; continue; }
  pc = 0x1100340c; continue;
 }
 0x1100340c => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.sub8((cpu.ecx as u8), cpu.r8(0x0u32.wrapping_add(cpu.esi))); }
  if !cpu.zf { cpu.poll(); pc = 0x11003406; continue; }
  pc = 0x11003415; continue;
 }
 0x11003415 => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if !cpu.zf { pc = 0x1100341d; continue; }
  pc = 0x11003419; continue;
 }
 0x11003419 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11003463; continue;
 }
 0x1100341d => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1)); cpu.esi = v; }
  pc = 0x11003436; continue;
 }
 0x11003430 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11003436; continue;
 }
 0x11003436 => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11003448; continue; }
  pc = 0x1100343a; continue;
 }
 0x1100343a => {
  { cpu.sub32(cpu.edx, cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); }
  if (cpu.sf == cpu.of) { pc = 0x11003448; continue; }
  pc = 0x1100343f; continue;
 }
 0x1100343f => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { cpu.sub8((cpu.ecx as u8), cpu.r8(0x0u32.wrapping_add(cpu.edi))); }
  if cpu.zf { cpu.poll(); pc = 0x11003430; continue; }
  pc = 0x11003448; continue;
 }
 0x11003448 => {
  { cpu.sub32(cpu.edx, cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { pc = 0x11003455; continue; }
  pc = 0x1100344d; continue;
 }
 0x1100344d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  pc = 0x11003463; continue;
 }
 0x11003455 => {
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if !cpu.zf { pc = 0x1100345d; continue; }
  pc = 0x11003459; continue;
 }
 0x11003459 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11003463; continue;
 }
 0x1100345d => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  cpu.poll(); pc = 0x110033ff; continue;
 }
 0x11003463 => {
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
pub fn f_1100346c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100346c); }
 let mut pc: u32 = 0x1100346c;
 loop { match pc {
 0x1100346c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x1102aaf8u32; cpu.esi = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x11003497; continue; }
  pc = 0x1100347d; continue;
 }
 0x1100347d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  pc = 0x11003497; continue;
 }
 0x11003481 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x1100348b; continue;
 }
 0x11003486 => {
  { cpu.sub8((cpu.ecx as u8), cpu.r8(0x0u32.wrapping_add(cpu.edx))); }
  if cpu.zf { pc = 0x11003491; continue; }
  pc = 0x1100348a; continue;
 }
 0x1100348a => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x1100348b; continue;
 }
 0x1100348b => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x11003486; continue; }
  pc = 0x11003491; continue;
 }
 0x11003491 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x1100349c; continue; }
  pc = 0x11003496; continue;
 }
 0x11003496 => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  pc = 0x11003497; continue;
 }
 0x11003497 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edx)), 0x0u8); }
  if !cpu.zf { cpu.poll(); pc = 0x11003481; continue; }
  pc = 0x1100349c; continue;
 }
 0x1100349c => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edx)), 0x0u8); }
  if !cpu.zf { pc = 0x110034a7; continue; }
  pc = 0x110034a1; continue;
 }
 0x110034a1 => {
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x110034cf; continue;
 }
 0x110034a7 => {
  { let v: u32 = cpu.edx; cpu.edi = v; }
  pc = 0x110034c6; continue;
 }
 0x110034ab => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x110034bf; continue;
 }
 0x110034b0 => {
  { cpu.sub8((cpu.ecx as u8), cpu.r8(0x0u32.wrapping_add(cpu.edx))); }
  if !cpu.zf { pc = 0x110034be; continue; }
  pc = 0x110034b4; continue;
 }
 0x110034b4 => {
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x110034cf; continue;
 }
 0x110034be => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x110034bf; continue;
 }
 0x110034bf => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x110034b0; continue; }
  pc = 0x110034c5; continue;
 }
 0x110034c5 => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  pc = 0x110034c6; continue;
 }
 0x110034c6 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edx)), 0x0u8); }
  if !cpu.zf { cpu.poll(); pc = 0x110034ab; continue; }
  pc = 0x110034cb; continue;
 }
 0x110034cb => {
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x110034cf; continue;
 }
 0x110034cf => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110034d4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110034d4); }
 let mut pc: u32 = 0x110034d4;
 loop { match pc {
 0x110034d4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110034e6); f_11002f40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x110034f4); f_11002b2c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003500(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003500); }
 let mut pc: u32 = 0x11003500;
 loop { match pc {
 0x11003500 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x11003505; continue;
 }
 0x11003505 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(2))); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.and16((cpu.edx as u16), (cpu.edx as u16)); }
  if !cpu.zf { cpu.poll(); pc = 0x11003505; continue; }
  pc = 0x11003512; continue;
 }
 0x11003512 => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003514(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003514); }
 let mut pc: u32 = 0x11003514;
 loop { match pc {
 0x11003514 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11003522); f_11003500(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  if (cpu.cf || cpu.zf) { pc = 0x11003543; continue; }
  pc = 0x11003532; continue;
 }
 0x11003532 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.eax)); cpu.esi = (cpu.esi & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.esi as u16); cpu.w16(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x2u32); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  if (!cpu.cf && !cpu.zf) { cpu.poll(); pc = 0x11003532; continue; }
  pc = 0x11003543; continue;
 }
 0x11003543 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u16 = 0x0u16; cpu.w16(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(2)), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003554(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003554); }
 let mut pc: u32 = 0x11003554;
 loop { match pc {
 0x11003554 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11003565); f_110036d4(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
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
pub fn f_11003580(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003580); }
 let mut pc: u32 = 0x11003580;
 loop { match pc {
 0x11003580 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffd8u32); cpu.esp = v; }
  { let v: u32 = 0x11025560u32; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  cpu.push(0x11003595); f_11005728(cpu);
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1100362fu32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u16 = 0x8u16; cpu.w16(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110035b6); f_11003740(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x110035dfu32; cpu.push(v); }
  cpu.push(0x110035d6); f_110042d6(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110035df(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110035df); }
 let mut pc: u32 = 0x110035df;
 loop { match pc {
 0x110035df => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.eax))); cpu.eax = v; }
  { let v: u8 = cpu.xor8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.call(0x110035e7); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1100362f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100362f); }
 let mut pc: u32 = 0x1100362f;
 loop { match pc {
 0x1100362f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11003644); f_11003740(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.edx), v); }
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
pub fn f_1100365e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100365e); }
 let mut pc: u32 = 0x1100365e;
 loop { match pc {
 0x1100365e => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x1100368a; continue; }
  pc = 0x11003669; continue;
 }
 0x11003669 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.eax), v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100367a); f_110037b0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if cpu.zf { pc = 0x1100368a; continue; }
  pc = 0x11003683; continue;
 }
 0x11003683 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11003689); f_11018cd0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1100368a; continue;
 }
 0x1100368a => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1100368d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100368d); }
 let mut pc: u32 = 0x1100368d;
 loop { match pc {
 0x1100368d => {
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x0u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.eax))); cpu.eax = v; }
  { let v: u8 = cpu.xor8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.call(0x11003695); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110036d4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110036d4); }
 let mut pc: u32 = 0x110036d4;
 loop { match pc {
 0x110036d4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffdcu32); cpu.esp = v; }
  { let v: u32 = 0x11025584u32; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  cpu.push(0x110036e8); f_11005728(cpu);
  { let v = 0x4u32; cpu.push(v); }
  cpu.push(0x110036ef); f_11018d04(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11003721; continue; }
  pc = 0x110036f7; continue;
 }
 0x110036f7 => {
  { let v: u16 = 0x14u16; cpu.w16(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1100370a); f_11020460(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.eax), v); }
  { let v: u16 = 0x8u16; cpu.w16(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  pc = 0x11003724; continue;
 }
 0x11003721 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  pc = 0x11003724; continue;
 }
 0x11003724 => {
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003740(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003740); }
 let mut pc: u32 = 0x11003740;
 loop { match pc {
 0x11003740 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffdcu32); cpu.esp = v; }
  { let v: u32 = 0x110255b4u32; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  cpu.push(0x11003754); f_11005728(cpu);
  { let v = 0x4u32; cpu.push(v); }
  cpu.push(0x1100375b); f_11018d04(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11003790; continue; }
  pc = 0x11003763; continue;
 }
 0x11003763 => {
  { let v: u16 = 0x14u16; cpu.w16(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11003778); f_11020460(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.edx), v); }
  { let v: u16 = 0x8u16; cpu.w16(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x11003793; continue;
 }
 0x11003790 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x11003793; continue;
 }
 0x11003793 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110037b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110037b0); }
 let mut pc: u32 = 0x110037b0;
 loop { match pc {
 0x110037b0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.eax), v); }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x110037e8; continue; }
  pc = 0x110037c4; continue;
 }
 0x110037c4 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.edx), v); }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110037d8); f_11022718(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if cpu.zf { pc = 0x110037e8; continue; }
  pc = 0x110037e1; continue;
 }
 0x110037e1 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110037e7); f_11018cd0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x110037e8; continue;
 }
 0x110037e8 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110037ec(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110037ec); }
 let mut pc: u32 = 0x110037ec;
 loop { match pc {
 0x110037ec => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffdcu32); cpu.esp = v; }
  { let v: u32 = 0x110255dcu32; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  cpu.push(0x11003800); f_11005728(cpu);
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x11003740u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11003819); f_11003740(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = 0xffffffdcu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x1100368du32; cpu.push(v); }
  cpu.push(0x1100382a); f_110042d6(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003834(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003834); }
 let mut pc: u32 = 0x11003834;
 loop { match pc {
 0x11003834 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffdcu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = 0x110255f4u32; cpu.eax = v; }
  cpu.push(0x1100384c); f_11005728(cpu);
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if cpu.zf { pc = 0x110038a4; continue; }
  pc = 0x11003850; continue;
 }
 0x11003850 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.edx), v); }
  { let v = 0x3u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11003864); f_11022718(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x4u32; cpu.push(v); }
  cpu.push(0x1100386e); f_11018d04(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1100389f; continue; }
  pc = 0x11003876; continue;
 }
 0x11003876 => {
  { let v: u16 = 0x14u16; cpu.w16(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11003888); f_11020460(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.eax), v); }
  { let v: u16 = 0x8u16; cpu.w16(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  pc = 0x110038a2; continue;
 }
 0x1100389f => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  pc = 0x110038a2; continue;
 }
 0x110038a2 => {
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x110038a4; continue;
 }
 0x110038a4 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110038b6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110038b6); }
 let mut pc: u32 = 0x110038b6;
 loop { match pc {
 0x110038b6 => {
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x0u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.adc8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.or8((cpu.eax as u8), 0x0u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  cpu.unimplemented(0x110038be, "Retf");
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110038cb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110038cb); }
 let mut pc: u32 = 0x110038cb;
 loop { match pc {
 0x110038cb => {
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x0u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.eax))); cpu.eax = v; }
  { let v: u8 = cpu.xor8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.call(0x110038d3); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003910(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003910); }
 let mut pc: u32 = 0x11003910;
 loop { match pc {
 0x11003910 => {
  { let v: u32 = cpu.ebx; cpu.esp = v; }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  cpu.poll(); pc = cpu.eax; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003917(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003917); }
 let mut pc: u32 = 0x11003917;
 loop { match pc {
 0x11003917 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11003928; continue; }
  pc = 0x11003921; continue;
 }
 0x11003921 => {
  { let v: u32 = 0x1102570cu32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11003928 => {
  { let v: u32 = cpu.r16(0x6u32.wrapping_add(cpu.eax)) as u32; cpu.edx = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003930(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003930); }
 let mut pc: u32 = 0x11003930;
 loop { match pc {
 0x11003930 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), 0x0u32); }
  if cpu.zf { pc = 0x11003a80; continue; }
  pc = 0x11003946; continue;
 }
 0x11003946 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x30u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x2cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x0u32); }
  if !cpu.zf { pc = 0x110039a5; continue; }
  pc = 0x11003978; continue;
 }
 0x11003978 => {
  cpu.push(0x1100397d); f_11005a28(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = 0xbu32; cpu.w32(0x14u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.push(0x1100399e); cpu.call(t);
  cpu.push(0x110039a3); f_11005a50(cpu);
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110039a5 => {
  cpu.push(0x110039aa); f_11005a28(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x11003a7b; continue; }
  pc = 0x110039bd; continue;
 }
 0x110039bd => {
  { let v: u32 = 0xau32; cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if !cpu.zf { pc = 0x110039c8; continue; }
  pc = 0x110039c7; continue;
 }
 0x110039c7 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  pc = 0x110039c8; continue;
 }
 0x110039c8 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.edx), v); }
  { cpu.sub8(cpu.r8(0x44u32.wrapping_add(cpu.ebx)), 0x0u8); }
  if cpu.zf { pc = 0x110039e3; continue; }
  pc = 0x110039de; continue;
 }
 0x110039de => {
  { let v: u32 = 0x46u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  pc = 0x110039e5; continue;
 }
 0x110039e3 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x110039e5; continue;
 }
 0x110039e5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.edx), v); }
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if cpu.zf { pc = 0x11003a06; continue; }
  pc = 0x110039fb; continue;
 }
 0x110039fb => {
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  cpu.push(0x11003a03); f_11003917(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11003a08; continue;
 }
 0x11003a06 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x11003a08; continue;
 }
 0x11003a08 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  pc = 0x11003a4a; continue;
 }
 0x11003a3a => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x24u32.wrapping_add(cpu.edx))); cpu.w32(0x24u32.wrapping_add(cpu.edx), v); }
  pc = 0x11003a4a; continue;
 }
 0x11003a4a => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11003a55; continue; }
  pc = 0x11003a4e; continue;
 }
 0x11003a4e => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x11003a3a; continue; }
  pc = 0x11003a55; continue;
 }
 0x11003a55 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x20u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.push(0x11003a71); cpu.call(t);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { cpu.poll(); pc = 0x110039bd; continue; }
  pc = 0x11003a7b; continue;
 }
 0x11003a7b => {
  cpu.push(0x11003a80); f_11005a50(cpu);
  pc = 0x11003a80; continue;
 }
 0x11003a80 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003a82(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003a82); }
 let mut pc: u32 = 0x11003a82;
 loop { match pc {
 0x11003a82 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if !cpu.zf { pc = 0x11003a98; continue; }
  pc = 0x11003a90; continue;
 }
 0x11003a90 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11003a98 => {
  { let v: u16 = cpu.r16(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.ecx as u16), cpu.r16(0x4u32.wrapping_add(cpu.edx))); }
  if !cpu.zf { pc = 0x11003aa8; continue; }
  pc = 0x11003aa2; continue;
 }
 0x11003aa2 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x0u32.wrapping_add(cpu.edx))); }
  if cpu.zf { pc = 0x11003aad; continue; }
  pc = 0x11003aa8; continue;
 }
 0x11003aa8 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11003aad => {
  { let v: u16 = cpu.r16(0x4u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.ecx as u16) | cpu.r16(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { cpu.and8((cpu.ecx as u8), 0x80u8); }
  if cpu.zf { pc = 0x11003abf; continue; }
  pc = 0x11003aba; continue;
 }
 0x11003aba => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11003abf => {
  { let v: u32 = cpu.r16(0x6u32.wrapping_add(cpu.eax)) as u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.r16(0x6u32.wrapping_add(cpu.edx)) as u32; cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  pc = 0x11003acb; continue;
 }
 0x11003acb => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edx)) as i8 as i32 as u32; cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  if cpu.zf { pc = 0x11003adc; continue; }
  pc = 0x11003ad7; continue;
 }
 0x11003ad7 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11003adc => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { cpu.poll(); pc = 0x11003acb; continue; }
  pc = 0x11003ae0; continue;
 }
 0x11003ae0 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003ae8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003ae8); }
 let mut pc: u32 = 0x11003ae8;
 loop { match pc {
 0x11003ae8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r16(0x12u32.wrapping_add(cpu.eax)) as u32; cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.ebx = v; }
  pc = 0x11003afe; continue;
 }
 0x11003afe => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11003b6b; continue; }
  pc = 0x11003b04; continue;
 }
 0x11003b04 => {
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.ebx)), 0x8u8); }
  if !cpu.zf { pc = 0x11003b66; continue; }
  pc = 0x11003b0a; continue;
 }
 0x11003b0a => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11003b1b; continue; }
  pc = 0x11003b10; continue;
 }
 0x11003b10 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x3u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x3u32); }
  if cpu.zf { pc = 0x11003b1f; continue; }
  pc = 0x11003b1b; continue;
 }
 0x11003b1b => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x11003b24; continue;
 }
 0x11003b1f => {
  { let v: u32 = 0x1u32; cpu.edx = v; }
  pc = 0x11003b24; continue;
 }
 0x11003b24 => {
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11003b2e); f_11003a82(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11003b45; continue; }
  pc = 0x11003b35; continue;
 }
 0x11003b35 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11003b45; continue; }
  pc = 0x11003b3b; continue;
 }
 0x11003b3b => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x11003bdb; continue;
 }
 0x11003b45 => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.esi)), 0x4u8); }
  if cpu.zf { pc = 0x11003b66; continue; }
  pc = 0x11003b4b; continue;
 }
 0x11003b4b => {
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11003b58); f_11003ae8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11003b66; continue; }
  pc = 0x11003b5f; continue;
 }
 0x11003b5f => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x11003bdb; continue;
 }
 0x11003b66 => {
  { let v: u32 = cpu.ebx.wrapping_add(0xcu32); cpu.ebx = v; }
  cpu.poll(); pc = 0x11003afe; continue;
 }
 0x11003b6b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r16(0x10u32.wrapping_add(cpu.edx)) as u32; cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.ebx = v; }
  pc = 0x11003b75; continue;
 }
 0x11003b75 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11003bd9; continue; }
  pc = 0x11003b7b; continue;
 }
 0x11003b7b => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11003b8c; continue; }
  pc = 0x11003b81; continue;
 }
 0x11003b81 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x3u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x3u32); }
  if cpu.zf { pc = 0x11003b90; continue; }
  pc = 0x11003b8c; continue;
 }
 0x11003b8c => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x11003b95; continue;
 }
 0x11003b90 => {
  { let v: u32 = 0x1u32; cpu.edx = v; }
  pc = 0x11003b95; continue;
 }
 0x11003b95 => {
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11003b9f); f_11003a82(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11003bb3; continue; }
  pc = 0x11003ba6; continue;
 }
 0x11003ba6 => {
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11003bb3; continue; }
  pc = 0x11003bac; continue;
 }
 0x11003bac => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x11003bdb; continue;
 }
 0x11003bb3 => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.esi)), 0x4u8); }
  if cpu.zf { pc = 0x11003bd4; continue; }
  pc = 0x11003bb9; continue;
 }
 0x11003bb9 => {
  { let v = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11003bc6); f_11003ae8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11003bd4; continue; }
  pc = 0x11003bcd; continue;
 }
 0x11003bcd => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x11003bdb; continue;
 }
 0x11003bd4 => {
  { let v: u32 = cpu.ebx.wrapping_add(0xcu32); cpu.ebx = v; }
  cpu.poll(); pc = 0x11003b75; continue;
 }
 0x11003bd9 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11003bdb; continue;
 }
 0x11003bdb => {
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
pub fn f_11003be2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003be2); }
 let mut pc: u32 = 0x11003be2;
 loop { match pc {
 0x11003be2 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  pc = 0x11003bf2; continue;
 }
 0x11003bf2 => {
  { cpu.sub32(cpu.esi, cpu.ebx); }
  if !cpu.zf { pc = 0x11003c00; continue; }
  pc = 0x11003bf6; continue;
 }
 0x11003bf6 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x11003ceb; continue;
 }
 0x11003c00 => {
  { let v: u32 = cpu.r16(0x4u32.wrapping_add(cpu.ebx)) as u32; cpu.edi = v; }
  { let v: u32 = cpu.r16(0x4u32.wrapping_add(cpu.esi)) as u32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & cpu.edi; cpu.ecx = v; }
  { cpu.and8((cpu.ecx as u8), 0x10u8); }
  if cpu.zf { pc = 0x11003c7d; continue; }
  pc = 0x11003c15; continue;
 }
 0x11003c15 => {
  { let v: u32 = cpu.edi & 0x300u32; cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) & 0x300u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.edi, cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); }
  if cpu.zf { pc = 0x11003c6d; continue; }
  pc = 0x11003c27; continue;
 }
 0x11003c27 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11003c69; continue; }
  pc = 0x11003c2b; continue;
 }
 0x11003c2b => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx & 0x300u32; cpu.edx = v; }
  { let v: u32 = cpu.eax & 0x300u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if cpu.zf { pc = 0x11003c69; continue; }
  pc = 0x11003c3f; continue;
 }
 0x11003c3f => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x300u32; cpu.eax = v; }
  { let v: u32 = !cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax & cpu.edi; cpu.eax = v; }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x3u8); }
  if cpu.zf { pc = 0x11003c57; continue; }
  pc = 0x11003c50; continue;
 }
 0x11003c50 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11003ceb; continue;
 }
 0x11003c57 => {
  { let v: u32 = cpu.edi | 0x300u32; cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)) | 0x300u32; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.edi, cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); }
  if cpu.zf { pc = 0x11003c6d; continue; }
  pc = 0x11003c69; continue;
 }
 0x11003c69 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11003ceb; continue;
 }
 0x11003c6d => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  cpu.poll(); pc = 0x11003bf2; continue;
 }
 0x11003c7d => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx & cpu.edi; cpu.edx = v; }
  { cpu.and8(((cpu.edx >> 8) as u8), 0x4u8); }
  if cpu.zf { pc = 0x11003caf; continue; }
  pc = 0x11003c87; continue;
 }
 0x11003c87 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0xcu32.wrapping_add(cpu.esi))); }
  if cpu.zf { pc = 0x11003c9f; continue; }
  pc = 0x11003c8f; continue;
 }
 0x11003c8f => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11003c9b; continue; }
  pc = 0x11003c93; continue;
 }
 0x11003c93 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.eax, cpu.r32(0xcu32.wrapping_add(cpu.esi))); cpu.eax = v; }
  if cpu.zf { pc = 0x11003c9f; continue; }
  pc = 0x11003c9b; continue;
 }
 0x11003c9b => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11003ceb; continue;
 }
 0x11003c9f => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  cpu.poll(); pc = 0x11003bf2; continue;
 }
 0x11003caf => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11003cb6); f_11003a82(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11003cc4; continue; }
  pc = 0x11003cbd; continue;
 }
 0x11003cbd => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x11003ceb; continue;
 }
 0x11003cc4 => {
  { cpu.and32(cpu.edi, 0x2u32); }
  if cpu.zf { pc = 0x11003ce9; continue; }
  pc = 0x11003ccc; continue;
 }
 0x11003ccc => {
  { cpu.and8(cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if cpu.zf { pc = 0x11003ce9; continue; }
  pc = 0x11003cd2; continue;
 }
 0x11003cd2 => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebx)), 0x4u8); }
  if cpu.zf { pc = 0x11003ce9; continue; }
  pc = 0x11003cd8; continue;
 }
 0x11003cd8 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11003ce4); f_11003ae8(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  pc = 0x11003ceb; continue;
 }
 0x11003ce9 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11003ceb; continue;
 }
 0x11003ceb => {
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
pub fn f_11003cf1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003cf1); }
 let mut pc: u32 = 0x11003cf1;
 loop { match pc {
 0x11003cf1 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11003cfe); f_110181bc(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11003d3d; continue; }
  pc = 0x11003d03; continue;
 }
 0x11003d03 => {
  { cpu.sub32(cpu.ebx, 0x80u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11003d1a; continue; }
  pc = 0x11003d0b; continue;
 }
 0x11003d0b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.edx)), 0x1u8); }
  if cpu.zf { pc = 0x11003d1f; continue; }
  pc = 0x11003d1a; continue;
 }
 0x11003d1a => {
  cpu.push(0x11003d1f); f_11019f14(cpu);
  pc = 0x11003d1f; continue;
 }
 0x11003d1f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.or32(cpu.r32(0x4u32.wrapping_add(cpu.eax)), 0x1u32); cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11003d3d => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003d40(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003d40); }
 let mut pc: u32 = 0x11003d40;
 loop { match pc {
 0x11003d40 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x28u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x11003d64; continue; }
  pc = 0x11003d55; continue;
 }
 0x11003d55 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.r32(0x4u32.wrapping_add(cpu.eax)), 0xfffffffeu32); cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11003d64 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11003d6a); f_110180b4(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003d6d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003d6d); }
 let mut pc: u32 = 0x11003d6d;
 loop { match pc {
 0x11003d6d => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11003d86); f_11003be2(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11003d97; continue; }
  pc = 0x11003d8d; continue;
 }
 0x11003d8d => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x11003e29; continue;
 }
 0x11003d97 => {
  { let v: u32 = cpu.r16(0x4u32.wrapping_add(cpu.edi)) as u32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r16(0x4u32.wrapping_add(cpu.esi)) as u32; cpu.ebx = v; }
  { cpu.and8((cpu.ebx as u8), 0x20u8); }
  if cpu.zf { pc = 0x11003ded; continue; }
  pc = 0x11003da7; continue;
 }
 0x11003da7 => {
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11003db5); f_11003be2(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11003dc3; continue; }
  pc = 0x11003dbc; continue;
 }
 0x11003dbc => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x11003e29; continue;
 }
 0x11003dc3 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.r16(0x4u32.wrapping_add(cpu.esi)) as u32; cpu.ebx = v; }
  { cpu.and8((cpu.ebx as u8), 0x10u8); }
  if !cpu.zf { pc = 0x11003dd3; continue; }
  pc = 0x11003dcf; continue;
 }
 0x11003dcf => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11003e29; continue;
 }
 0x11003dd3 => {
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11003ddf); f_11003be2(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11003ded; continue; }
  pc = 0x11003de6; continue;
 }
 0x11003de6 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x11003e29; continue;
 }
 0x11003ded => {
  { cpu.and8((cpu.ebx as u8), 0x10u8); }
  if cpu.zf { pc = 0x11003e27; continue; }
  pc = 0x11003df2; continue;
 }
 0x11003df2 => {
  { cpu.and8(cpu.r8(0x14u32.wrapping_add(cpu.ebp)), 0x1u8); }
  if cpu.zf { pc = 0x11003dff; continue; }
  pc = 0x11003df8; continue;
 }
 0x11003df8 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x11003e29; continue;
 }
 0x11003dff => {
  { cpu.and8(cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x10u8); }
  if !cpu.zf { pc = 0x11003e09; continue; }
  pc = 0x11003e05; continue;
 }
 0x11003e05 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11003e29; continue;
 }
 0x11003e09 => {
  { cpu.and8((cpu.ebx as u8), 0x40u8); }
  if cpu.zf { pc = 0x11003e27; continue; }
  pc = 0x11003e0e; continue;
 }
 0x11003e0e => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx & 0x300u32; cpu.edx = v; }
  { let v: u32 = cpu.ebx & 0x300u32; cpu.ebx = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  { let v: u8 = (cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.and32(cpu.eax, 0x1u32); cpu.eax = v; }
  pc = 0x11003e29; continue;
 }
 0x11003e27 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11003e29; continue;
 }
 0x11003e29 => {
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
pub fn f_11003e2f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003e2f); }
 let mut pc: u32 = 0x11003e2f;
 loop { match pc {
 0x11003e2f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x10u8); }
  if cpu.zf { pc = 0x11003e81; continue; }
  pc = 0x11003e44; continue;
 }
 0x11003e44 => {
  { let v: u32 = cpu.and32(cpu.eax, 0x7u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x11003e57; continue; }
  pc = 0x11003e4a; continue;
 }
 0x11003e4a => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x11003e63; continue; }
  pc = 0x11003e4d; continue;
 }
 0x11003e4d => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x11003e6c; continue; }
  pc = 0x11003e50; continue;
 }
 0x11003e50 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x2u32); cpu.eax = v; }
  if cpu.zf { pc = 0x11003e75; continue; }
  pc = 0x11003e55; continue;
 }
 0x11003e55 => {
  pc = 0x11003eb3; continue;
 }
 0x11003e57 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x11003e5d); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11003e63 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x11003e69); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11003e6c => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let a = cpu.edx; let b = cpu.ecx; { let v: u32 = b; cpu.edx = v; } { let v: u32 = a; cpu.ecx = v; } }
  let t = cpu.esi; cpu.push(0x11003e72); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11003e75 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x11003e7b); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11003e81 => {
  { let v: u32 = cpu.and32(cpu.eax, 0x7u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x11003e95; continue; }
  pc = 0x11003e87; continue;
 }
 0x11003e87 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x11003e9f; continue; }
  pc = 0x11003e8a; continue;
 }
 0x11003e8a => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x11003ea6; continue; }
  pc = 0x11003e8d; continue;
 }
 0x11003e8d => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x2u32); cpu.eax = v; }
  if cpu.zf { pc = 0x11003eaf; continue; }
  pc = 0x11003e92; continue;
 }
 0x11003e92 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11003e95 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x11003e99); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11003e9f => {
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x11003ea3); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11003ea6 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  let t = cpu.esi; cpu.push(0x11003eac); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11003eaf => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.esi; cpu.push(0x11003eb3); cpu.call(t);
  pc = 0x11003eb3; continue;
 }
 0x11003eb3 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003eb6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003eb6); }
 let mut pc: u32 = 0x11003eb6;
 loop { match pc {
 0x11003eb6 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x2u32; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  if !cpu.zf { pc = 0x11003ed0; continue; }
  pc = 0x11003ecd; continue;
 }
 0x11003ecd => {
  { let v: u32 = cpu.ebx.wrapping_add(0xfffffffeu32); cpu.ebx = v; }
  pc = 0x11003ed0; continue;
 }
 0x11003ed0 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), 0x0u32); }
  if cpu.zf { pc = 0x11003f42; continue; }
  pc = 0x11003ee1; continue;
 }
 0x11003ee1 => {
  cpu.push(0x11003ee6); f_11005a28(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = 0x3u32; cpu.w32(0x14u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x18u32.wrapping_add(cpu.ecx), v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11003f10); f_11003917(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x1cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.push(0x11003f3d); cpu.call(t);
  cpu.push(0x11003f42); f_11005a50(cpu);
  pc = 0x11003f42; continue;
 }
 0x11003f42 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0x7u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x11003f58; continue; }
  pc = 0x11003f4b; continue;
 }
 0x11003f4b => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x11003f61; continue; }
  pc = 0x11003f4e; continue;
 }
 0x11003f4e => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x11003f67; continue; }
  pc = 0x11003f51; continue;
 }
 0x11003f51 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x2u32); cpu.eax = v; }
  if cpu.zf { pc = 0x11003f6f; continue; }
  pc = 0x11003f56; continue;
 }
 0x11003f56 => {
  pc = 0x11003f73; continue;
 }
 0x11003f58 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x11003f5c); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x11003f73; continue;
 }
 0x11003f61 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x11003f65); cpu.call(t);
  pc = 0x11003f73; continue;
 }
 0x11003f67 => {
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  let t = cpu.edi; cpu.push(0x11003f6d); cpu.call(t);
  pc = 0x11003f73; continue;
 }
 0x11003f6f => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x11003f73); cpu.call(t);
  pc = 0x11003f73; continue;
 }
 0x11003f73 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003f78(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003f78); }
 let mut pc: u32 = 0x11003f78;
 loop { match pc {
 0x11003f78 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0x7u32); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x11003f91; continue; }
  pc = 0x11003f84; continue;
 }
 0x11003f84 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x11003f9a; continue; }
  pc = 0x11003f87; continue;
 }
 0x11003f87 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x11003fa2; continue; }
  pc = 0x11003f8a; continue;
 }
 0x11003f8a => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x2u32); cpu.eax = v; }
  if cpu.zf { pc = 0x11003faa; continue; }
  pc = 0x11003f8f; continue;
 }
 0x11003f8f => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11003f91 => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(0x11003f97); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11003f9a => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(0x11003fa0); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11003fa2 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(0x11003fa8); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11003faa => {
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(0x11003fb0); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11003fb2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11003fb2); }
 let mut pc: u32 = 0x11003fb2;
 loop { match pc {
 0x11003fb2 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffc4u32); cpu.esp = v; }
  { let v: u32 = 0x11025658u32; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11003fc5); f_11005728(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r16(0x6u32.wrapping_add(cpu.ecx)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r16(0x4u32.wrapping_add(cpu.eax)) as u32; cpu.edi = v; }
  { cpu.and32(cpu.edi, 0x2u32); }
  if cpu.zf { pc = 0x1100401f; continue; }
  pc = 0x11004017; continue;
 }
 0x11004017 => {
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  pc = 0x11004021; continue;
 }
 0x1100401f => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x11004021; continue;
 }
 0x11004021 => {
  { cpu.and32(cpu.edi, 0x30u32); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  if cpu.zf { pc = 0x1100402f; continue; }
  pc = 0x1100402c; continue;
 }
 0x1100402c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  pc = 0x1100402f; continue;
 }
 0x1100402f => {
  { let v: u32 = 0x46u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11004038); f_11003cf1(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x10u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u16 = (cpu.edi as u16); cpu.w16(0x18u32.wrapping_add(cpu.ecx), v); }
  { let v: u16 = cpu.r16(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x1au32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x14u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x2cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x11003d40u32; cpu.w32(0x1cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x34u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x38u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x20u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x45u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = 0x1u8; cpu.w8(0x44u32.wrapping_add(cpu.edx), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x46u32); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110040f0); f_11002b2c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), 0x0u32); }
  if cpu.zf { pc = 0x11004207; continue; }
  pc = 0x11004108; continue;
 }
 0x11004108 => {
  cpu.push(0x1100410d); f_11003930(cpu);
  { cpu.sub32(cpu.r32(0x2cu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x11004207; continue; }
  pc = 0x11004117; continue;
 }
 0x11004117 => {
  cpu.push(0x1100411c); f_11005a28(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x30u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x2cu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x14u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.ecx), v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11004180); f_11003917(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x44u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x110041a2; continue; }
  pc = 0x1100419a; continue;
 }
 0x1100419a => {
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x46u32); cpu.ecx = v; }
  pc = 0x110041a8; continue;
 }
 0x110041a2 => {
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  pc = 0x110041a8; continue;
 }
 0x110041a8 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  pc = 0x110041eb; continue;
 }
 0x110041db => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x24u32.wrapping_add(cpu.edx))); cpu.w32(0x24u32.wrapping_add(cpu.edx), v); }
  pc = 0x110041eb; continue;
 }
 0x110041eb => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110041f6; continue; }
  pc = 0x110041ef; continue;
 }
 0x110041ef => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x110041db; continue; }
  pc = 0x110041f6; continue;
 }
 0x110041f6 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.push(0x11004202); cpu.call(t);
  cpu.push(0x11004207); f_11005a50(cpu);
  pc = 0x11004207; continue;
 }
 0x11004207 => {
  { cpu.and8(cpu.r8(0xffffffd8u32.wrapping_add(cpu.ebp)), 0x1u8); }
  if cpu.zf { pc = 0x11004257; continue; }
  pc = 0x1100420d; continue;
 }
 0x1100420d => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = 0x8u16; cpu.w16(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x46u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11004235); f_11003e2f(cpu);
  { let v: u16 = 0x0u16; cpu.w16(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x1100424a; continue;
 }
 0x1100424a => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.edx), v); }
  pc = 0x11004257; continue;
 }
 0x11004257 => {
  { cpu.sub32(cpu.r32(0x2cu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x11004299; continue; }
  pc = 0x1100425d; continue;
 }
 0x1100425d => {
  { cpu.and8(cpu.r8(0xffffffd8u32.wrapping_add(cpu.ebp)), 0x2u8); }
  if cpu.zf { pc = 0x11004299; continue; }
  pc = 0x11004263; continue;
 }
 0x11004263 => {
  { let v: u16 = 0x14u16; cpu.w16(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r16(0x2cu32.wrapping_add(cpu.eax)) as u32; cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.r32(0x28u32.wrapping_add(cpu.ecx)); cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11004284); f_11003eb6(cpu);
  { let v: u16 = 0x0u16; cpu.w16(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  pc = 0x11004299; continue;
 }
 0x11004299 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffc4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffc4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffc8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0xeeffaceu32; cpu.push(v); }
  cpu.push(0x110042c6); f_1102415b(cpu);
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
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
pub fn f_11004200(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11004200); }
 let mut pc: u32 = 0x11004200;
 loop { match pc {
 0x11004200 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v: u8 = cpu.or8((cpu.eax as u8), ((cpu.ecx >> 8) as u8)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  { let v: u8 = cpu.sbb8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = ((cpu.edx >> 8) as u8).wrapping_add(((cpu.edx >> 8) as u8)); cpu.edx = (cpu.edx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  { let v = cpu.st(0) + cpu.rf32(0x0u32.wrapping_add(cpu.ecx)); cpu.set_st(0, v); }
  if cpu.zf { pc = 0x11004257; continue; }
  pc = 0x1100420d; continue;
 }
 0x1100420d => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = 0x8u16; cpu.w16(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x46u32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11004235); f_11003e2f(cpu);
  { let v: u16 = 0x0u16; cpu.w16(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x1100424a; continue;
 }
 0x1100424a => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.edx), v); }
  pc = 0x11004257; continue;
 }
 0x11004257 => {
  { cpu.sub32(cpu.r32(0x2cu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x11004299; continue; }
  pc = 0x1100425d; continue;
 }
 0x1100425d => {
  { cpu.and8(cpu.r8(0xffffffd8u32.wrapping_add(cpu.ebp)), 0x2u8); }
  if cpu.zf { pc = 0x11004299; continue; }
  pc = 0x11004263; continue;
 }
 0x11004263 => {
  { let v: u16 = 0x14u16; cpu.w16(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r16(0x2cu32.wrapping_add(cpu.eax)) as u32; cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.r32(0x28u32.wrapping_add(cpu.ecx)); cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11004284); f_11003eb6(cpu);
  { let v: u16 = 0x0u16; cpu.w16(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  pc = 0x11004299; continue;
 }
 0x11004299 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffc4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffc4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffc8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0xeeffaceu32; cpu.push(v); }
  cpu.push(0x110042c6); f_1102415b(cpu);
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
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
pub fn f_11004240(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11004240); }
 let mut pc: u32 = 0x11004240;
 loop { match pc {
 0x11004240 => {
  cpu.push(0x11004245); f_11005793(cpu);
  cpu.push(0x1100424a); f_11004473(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.edx), v); }
  { cpu.sub32(cpu.r32(0x2cu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x11004299; continue; }
  pc = 0x1100425d; continue;
 }
 0x1100425d => {
  { cpu.and8(cpu.r8(0xffffffd8u32.wrapping_add(cpu.ebp)), 0x2u8); }
  if cpu.zf { pc = 0x11004299; continue; }
  pc = 0x11004263; continue;
 }
 0x11004263 => {
  { let v: u16 = 0x14u16; cpu.w16(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r16(0x2cu32.wrapping_add(cpu.eax)) as u32; cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.r32(0x28u32.wrapping_add(cpu.ecx)); cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11004284); f_11003eb6(cpu);
  { let v: u16 = 0x0u16; cpu.w16(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  pc = 0x11004299; continue;
 }
 0x11004299 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffc4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffc4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffc8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0xeeffaceu32; cpu.push(v); }
  cpu.push(0x110042c6); f_1102415b(cpu);
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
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
pub fn f_1100428f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100428f); }
 let mut pc: u32 = 0x1100428f;
 loop { match pc {
 0x1100428f => {
  cpu.push(0x11004294); f_11005793(cpu);
  cpu.push(0x11004299); f_11004473(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffc4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xffffffc4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffc8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x3u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0xeeffaceu32; cpu.push(v); }
  cpu.push(0x110042c6); f_1102415b(cpu);
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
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
pub fn f_110042d6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110042d6); }
 let mut pc: u32 = 0x110042d6;
 loop { match pc {
 0x110042d6 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.ebp; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x24u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x110042fe); f_11003fb2(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x28u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11004303(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11004303); }
 let mut pc: u32 = 0x11004303;
 loop { match pc {
 0x11004303 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x11004321; continue; }
  pc = 0x1100431c; continue;
 }
 0x1100431c => {
  cpu.push(0x11004321); f_11005793(cpu);
  pc = 0x11004321; continue;
 }
 0x11004321 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.push(v); }
  { let v = cpu.r32(0x24u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  { cpu.sub8(cpu.r8(0x44u32.wrapping_add(cpu.ebx)), 0x0u8); }
  if cpu.zf { pc = 0x11004341; continue; }
  pc = 0x1100433c; continue;
 }
 0x1100433c => {
  { let v: u32 = 0x46u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  pc = 0x11004344; continue;
 }
 0x11004341 => {
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  pc = 0x11004344; continue;
 }
 0x11004344 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  cpu.push(0x1100434d); f_11003fb2(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x28u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11004354(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11004354); }
 let mut pc: u32 = 0x11004354;
 loop { match pc {
 0x11004354 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffb0u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x11004377; continue; }
  pc = 0x11004361; continue;
 }
 0x11004361 => {
  { let v: u32 = 0x26u32; cpu.w32(0xffffffb0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x2u32; cpu.w32(0xffffffb4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0xffffffb0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffc0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11004377; continue;
 }
 0x11004377 => {
  { let v: u32 = cpu.or32(cpu.r32(0x4u32.wrapping_add(cpu.ecx)), 0x2u32); cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = 0x7bu32; cpu.eax = v; }
  { let v: u32 = 0x7bu32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  cpu.push(0x1100438f); f_11005b96(cpu);
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11004393(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11004393); }
 let mut pc: u32 = 0x11004393;
 loop { match pc {
 0x11004393 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffe0u32); cpu.esp = v; }
  { let v: u32 = 0x11025698u32; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110043a6); f_11005728(cpu);
  { let v: u16 = 0x8u16; cpu.w16(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x110043bf); f_11003eb6(cpu);
  { let v: u16 = 0x0u16; cpu.w16(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  pc = 0x110043d4; continue;
 }
 0x110043d4 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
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
pub fn f_110043ca(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110043ca); }
 let mut pc: u32 = 0x110043ca;
 loop { match pc {
 0x110043ca => {
  cpu.push(0x110043cf); f_11005793(cpu);
  cpu.push(0x110043d4); f_11004473(cpu);
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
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
pub fn f_110043e5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110043e5); }
 let mut pc: u32 = 0x110043e5;
 loop { match pc {
 0x110043e5 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub8(cpu.r8(0x44u32.wrapping_add(cpu.ebx)), 0x0u8); }
  if cpu.zf { pc = 0x1100442b; continue; }
  pc = 0x110043f3; continue;
 }
 0x110043f3 => {
  { cpu.and8(cpu.r8(0x1au32.wrapping_add(cpu.ebx)), 0x2u8); }
  if cpu.zf { pc = 0x11004427; continue; }
  pc = 0x110043f9; continue;
 }
 0x110043f9 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r16(0x2cu32.wrapping_add(cpu.eax)) as u32; cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.r32(0x28u32.wrapping_add(cpu.ecx)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x46u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1100441a); f_11004393(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.edx), v); }
  pc = 0x11004427; continue;
 }
 0x11004427 => {
  { let v: u8 = 0x0u8; cpu.w8(0x44u32.wrapping_add(cpu.ebx), v); }
  pc = 0x1100442b; continue;
 }
 0x1100442b => {
  { cpu.sub8(cpu.r8(0x45u32.wrapping_add(cpu.ebx)), 0x0u8); }
  if cpu.zf { pc = 0x11004458; continue; }
  pc = 0x11004431; continue;
 }
 0x11004431 => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax)), 0x2u8); }
  if cpu.zf { pc = 0x11004454; continue; }
  pc = 0x1100443a; continue;
 }
 0x1100443a => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.eax)), 0x2u8); }
  if cpu.zf { pc = 0x11004454; continue; }
  pc = 0x11004440; continue;
 }
 0x11004440 => {
  { let v: u32 = cpu.r16(0x2cu32.wrapping_add(cpu.eax)) as u32; cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.r32(0x28u32.wrapping_add(cpu.eax)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x40u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  cpu.push(0x11004451); f_11004393(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x11004454; continue;
 }
 0x11004454 => {
  { let v: u8 = 0x0u8; cpu.w8(0x45u32.wrapping_add(cpu.ebx), v); }
  pc = 0x11004458; continue;
 }
 0x11004458 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edx)), 0x0u32); }
  if cpu.zf { pc = 0x1100446f; continue; }
  pc = 0x1100446a; continue;
 }
 0x1100446a => {
  cpu.push(0x1100446f); f_11003930(cpu);
  pc = 0x1100446f; continue;
 }
 0x1100446f => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11004473(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11004473); }
 let mut pc: u32 = 0x11004473;
 loop { match pc {
 0x11004473 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), 0x0u32); }
  if cpu.zf { pc = 0x110044a2; continue; }
  pc = 0x1100449d; continue;
 }
 0x1100449d => {
  cpu.push(0x110044a2); f_11003930(cpu);
  pc = 0x110044a2; continue;
 }
 0x110044a2 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r16(0x10u32.wrapping_add(cpu.eax)) as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x10u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110044ba); f_110043e5(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x1cu32.wrapping_add(cpu.ebx)); cpu.push(0x110044bf); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110044c2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110044c2); }
 let mut pc: u32 = 0x110044c2;
 loop { match pc {
 0x110044c2 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  pc = 0x110044cf; continue;
 }
 0x110044cf => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x110044d9; continue; }
  pc = 0x110044d5; continue;
 }
 0x110044d5 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11004542; continue;
 }
 0x110044d9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0x4u32.wrapping_add(cpu.esi))); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x110044ef; continue; }
  pc = 0x110044e7; continue;
 }
 0x110044e7 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x110044ef; continue;
 }
 0x110044ef => {
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110044f8); f_11003a82(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1100450b; continue; }
  pc = 0x110044ff; continue;
 }
 0x110044ff => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x11004542; continue;
 }
 0x1100450b => {
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.ebx)), 0x2u8); }
  if cpu.zf { pc = 0x1100453d; continue; }
  pc = 0x11004511; continue;
 }
 0x11004511 => {
  { let v: u32 = cpu.r16(0x10u32.wrapping_add(cpu.ebx)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ebx); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1100453d; continue; }
  pc = 0x1100451b; continue;
 }
 0x1100451b => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1100452a); f_110044c2(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1100453d; continue; }
  pc = 0x11004531; continue;
 }
 0x11004531 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x11004542; continue;
 }
 0x1100453d => {
  { let v: u32 = cpu.esi.wrapping_add(0xcu32); cpu.esi = v; }
  cpu.poll(); pc = 0x110044cf; continue;
 }
 0x11004542 => {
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
pub fn f_11004548(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11004548); }
 let mut pc: u32 = 0x11004548;
 loop { match pc {
 0x11004548 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x1100455e; continue; }
  pc = 0x11004559; continue;
 }
 0x11004559 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x1100459e; continue;
 }
 0x1100455e => {
  { let v: u32 = cpu.r16(0x10u32.wrapping_add(cpu.ebx)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11004571); f_110044c2(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1100457d; continue; }
  pc = 0x11004578; continue;
 }
 0x11004578 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x1100459e; continue;
 }
 0x1100457d => {
  { let v: u32 = cpu.r16(0x12u32.wrapping_add(cpu.ebx)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11004590); f_110044c2(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1100459c; continue; }
  pc = 0x11004597; continue;
 }
 0x11004597 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x1100459e; continue;
 }
 0x1100459c => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1100459e; continue;
 }
 0x1100459e => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110045a2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110045a2); }
 let mut pc: u32 = 0x110045a2;
 loop { match pc {
 0x110045a2 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff4u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x3cu32.wrapping_add(cpu.ebx), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11004764; continue; }
  pc = 0x110045bf; continue;
 }
 0x110045bf => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.edx)), 0x80u8); }
  if !cpu.zf { pc = 0x11004764; continue; }
  pc = 0x110045cc; continue;
 }
 0x110045cc => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.ecx)), 0x1u8); }
  { let v: u8 = (cpu.zf) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { let v: u32 = 0x46u32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0x1u8; cpu.w8(0x45u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.r32(0x18u32.wrapping_add(cpu.ebp))); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x40u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r16(0x4u32.wrapping_add(cpu.esi)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { cpu.and8((cpu.eax as u8), 0x30u8); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  if cpu.zf { pc = 0x11004606; continue; }
  pc = 0x110045ff; continue;
 }
 0x110045ff => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.r16(0x4u32.wrapping_add(cpu.esi)) as u32; cpu.edx = v; }
  pc = 0x11004606; continue;
 }
 0x11004606 => {
  { cpu.and8((cpu.eax as u8), 0x10u8); }
  if cpu.zf { pc = 0x1100462a; continue; }
  pc = 0x1100460a; continue;
 }
 0x1100460a => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebx)), 0x1u8); }
  if cpu.zf { pc = 0x1100462a; continue; }
  pc = 0x11004610; continue;
 }
 0x11004610 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x40u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  cpu.push(0x1100461b); f_11002b9c(cpu);
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x11004729; continue;
 }
 0x1100462a => {
  { cpu.and8((cpu.edx as u8), 0x1u8); }
  if cpu.zf { pc = 0x11004694; continue; }
  pc = 0x1100462f; continue;
 }
 0x1100462f => {
  { cpu.and8((cpu.eax as u8), 0x30u8); }
  if cpu.zf { pc = 0x11004694; continue; }
  pc = 0x11004633; continue;
 }
 0x11004633 => {
  { cpu.and8((cpu.eax as u8), 0x20u8); }
  if cpu.zf { pc = 0x11004640; continue; }
  pc = 0x11004637; continue;
 }
 0x11004637 => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11004648; continue;
 }
 0x11004640 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11004648; continue;
 }
 0x11004648 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  cpu.push(0x11004651); f_11003a82(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1100467f; continue; }
  pc = 0x11004658; continue;
 }
 0x11004658 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1100466a); f_11004548(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); }
  if cpu.zf { pc = 0x1100467f; continue; }
  pc = 0x11004678; continue;
 }
 0x11004678 => {
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1100467f; continue;
 }
 0x1100467f => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.r32(0x40u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  cpu.push(0x1100468c); f_11002b2c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x11004729; continue;
 }
 0x11004694 => {
  { cpu.and8(cpu.r8(0x18u32.wrapping_add(cpu.ebx)), 0x1u8); }
  if cpu.zf { pc = 0x110046fd; continue; }
  pc = 0x1100469a; continue;
 }
 0x1100469a => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  cpu.push(0x110046a3); f_11003a82(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110046c3; continue; }
  pc = 0x110046aa; continue;
 }
 0x110046aa => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x110046b6); f_11004548(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110046c3; continue;
 }
 0x110046c3 => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.esi)), 0x1u8); }
  if cpu.zf { pc = 0x110046ec; continue; }
  pc = 0x110046c9; continue;
 }
 0x110046c9 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x40u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  cpu.push(0x110046e0); f_11003e2f(cpu);
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x11004729; continue;
 }
 0x110046ec => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x40u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  cpu.push(0x110046f8); f_11002b2c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x11004729; continue;
 }
 0x110046fd => {
  { cpu.and8((cpu.eax as u8), 0x20u8); }
  if cpu.zf { pc = 0x1100471a; continue; }
  pc = 0x11004701; continue;
 }
 0x11004701 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.r32(0x40u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  cpu.push(0x1100470e); f_11002b2c(cpu);
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x11004729; continue;
 }
 0x1100471a => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x40u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  cpu.push(0x11004726); f_11002b2c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x11004729; continue;
 }
 0x11004729 => {
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x1100474d; continue; }
  pc = 0x1100472f; continue;
 }
 0x1100472f => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.esi)), 0x2u8); }
  if cpu.zf { pc = 0x11004749; continue; }
  pc = 0x11004735; continue;
 }
 0x11004735 => {
  { let v: u32 = cpu.r16(0x2cu32.wrapping_add(cpu.esi)) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x28u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11004746); f_11004393(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x11004749; continue;
 }
 0x11004749 => {
  { let v: u8 = 0x0u8; cpu.w8(0x44u32.wrapping_add(cpu.ebx), v); }
  pc = 0x1100474d; continue;
 }
 0x1100474d => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x0u32); }
  if cpu.zf { pc = 0x11004764; continue; }
  pc = 0x1100475f; continue;
 }
 0x1100475f => {
  cpu.push(0x11004764); f_11003930(cpu);
  pc = 0x11004764; continue;
 }
 0x11004764 => {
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
pub fn f_1100476b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100476b); }
 let mut pc: u32 = 0x1100476b;
 loop { match pc {
 0x1100476b => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.r32(0x4u32.wrapping_add(cpu.eax))); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r16(0x10u32.wrapping_add(cpu.ecx)) as u32; cpu.edx = v; }
  pc = 0x11004887; continue;
 }
 0x11004799 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1))) as u32; cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1))) as u32; cpu.ecx = v; }
  { let v: u16 = (cpu.esi as u16); cpu.w16(0x10u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.ecx, 0x1u32); cpu.ecx = v; }
  if cpu.cf { pc = 0x110047d7; continue; }
  pc = 0x110047bb; continue;
 }
 0x110047bb => {
  { let v: u32 = cpu.sub32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  if cpu.cf { pc = 0x11004885; continue; }
  pc = 0x110047c4; continue;
 }
 0x110047c4 => {
  if cpu.zf { pc = 0x11004816; continue; }
  pc = 0x110047c6; continue;
 }
 0x110047c6 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  if cpu.zf { pc = 0x11004860; continue; }
  pc = 0x110047cd; continue;
 }
 0x110047cd => {
  pc = 0x11004885; continue;
 }
 0x110047d7 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1102aafcu32, v); }
  { let v: u16 = 0x1u16; cpu.w16(0x12u32.wrapping_add(cpu.ecx), v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x7bu32; cpu.ecx = v; }
  { let v: u32 = 0x7bu32; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x1102aafcu32; cpu.ebx = v; }
  cpu.push(0x11004807); f_11005bab(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u16 = 0x0u16; cpu.w16(0x12u32.wrapping_add(cpu.eax), v); }
  pc = 0x11004885; continue;
 }
 0x11004816 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  pc = 0x11004831; continue;
 }
 0x11004822 => {
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x8u32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { pc = 0x1100482f; continue; }
  pc = 0x1100482a; continue;
 }
 0x1100482a => {
  { cpu.sub32(cpu.edx, cpu.r32(0x30u32.wrapping_add(cpu.ebx))); }
  if cpu.zf { pc = 0x11004837; continue; }
  pc = 0x1100482f; continue;
 }
 0x1100482f => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x11004831; continue;
 }
 0x11004831 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { cpu.poll(); pc = 0x11004822; continue; }
  pc = 0x11004837; continue;
 }
 0x11004837 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edx)), 0x0u32); }
  if cpu.zf { pc = 0x11004852; continue; }
  pc = 0x1100484d; continue;
 }
 0x1100484d => {
  cpu.push(0x11004852); f_11003930(cpu);
  pc = 0x11004852; continue;
 }
 0x11004852 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11004858); f_110043e5(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x1cu32.wrapping_add(cpu.ebx)); cpu.push(0x1100485d); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11004885; continue;
 }
 0x11004860 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.eax = v; }
  { let v = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1100487f); f_11005030(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11004885; continue;
 }
 0x11004885 => {
  { let v: u32 = cpu.esi; cpu.edx = v; }
  pc = 0x11004887; continue;
 }
 0x11004887 => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x11004894; continue; }
  pc = 0x1100488b; continue;
 }
 0x1100488b => {
  { cpu.sub32(cpu.edx, cpu.r32(0xcu32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { cpu.poll(); pc = 0x11004799; continue; }
  pc = 0x11004894; continue;
 }
 0x11004894 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1100489a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100489a); }
 let mut pc: u32 = 0x1100489a;
 loop { match pc {
 0x1100489a => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x110048a8); f_1100476b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110048ad(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110048ad); }
 let mut pc: u32 = 0x110048ad;
 loop { match pc {
 0x110048ad => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110048bc); f_1100476b(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110048ca(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110048ca); }
 let mut pc: u32 = 0x110048ca;
 loop { match pc {
 0x110048ca => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0x8u32); cpu.ebx = v; }
  pc = 0x11004904; continue;
 }
 0x110048da => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110048e5; continue; }
  pc = 0x110048e1; continue;
 }
 0x110048e1 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x1100490b; continue;
 }
 0x110048e5 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.push(v); }
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.push(v); }
  cpu.push(0x110048f6); f_11003d6d(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11004901; continue; }
  pc = 0x110048fd; continue;
 }
 0x110048fd => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x1100490b; continue;
 }
 0x11004901 => {
  { let v: u32 = cpu.ebx.wrapping_add(0x14u32); cpu.ebx = v; }
  pc = 0x11004904; continue;
 }
 0x11004904 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if !cpu.zf { cpu.poll(); pc = 0x110048da; continue; }
  pc = 0x11004909; continue;
 }
 0x11004909 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1100490b; continue;
 }
 0x1100490b => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11004917(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11004917); }
 let mut pc: u32 = 0x11004917;
 loop { match pc {
 0x11004917 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffccu32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0x4u32.wrapping_add(cpu.edi))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax)), 0x6u8); }
  if cpu.zf { pc = 0x110049cf; continue; }
  pc = 0x1100495c; continue;
 }
 0x1100495c => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11004966); f_1100476b(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edx)), 0xeeffaceu32); }
  if !cpu.zf { pc = 0x110049c5; continue; }
  pc = 0x11004974; continue;
 }
 0x11004974 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x110049c5; continue; }
  pc = 0x1100497a; continue;
 }
 0x1100497a => {
  pc = 0x110049a1; continue;
 }
 0x1100497c => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.push(v); }
  cpu.push(0x11004997); f_11003d6d(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110049c5; continue; }
  pc = 0x1100499e; continue;
 }
 0x1100499e => {
  { let v: u32 = cpu.ebx.wrapping_add(0x4u32); cpu.ebx = v; }
  pc = 0x110049a1; continue;
 }
 0x110049a1 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if !cpu.zf { cpu.poll(); pc = 0x1100497c; continue; }
  pc = 0x110049a6; continue;
 }
 0x110049a6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  cpu.push(0x110049be); f_11005877(cpu);
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  pc = 0x110049c5; continue;
 }
 0x110049c5 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x11004d1f; continue;
 }
 0x110049cf => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edx)), 0xeeffaceu32); }
  if cpu.zf { pc = 0x11004a4f; continue; }
  pc = 0x110049da; continue;
 }
 0x110049da => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edx)), 0x0u32); }
  if cpu.zf { pc = 0x11004a4f; continue; }
  pc = 0x110049ec; continue;
 }
 0x110049ec => {
  cpu.push(0x110049f1); f_11005a28(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = 0xcu32; cpu.w32(0x14u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x34u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.push(0x11004a4a); cpu.call(t);
  cpu.push(0x11004a4f); f_11005a50(cpu);
  pc = 0x11004a4f; continue;
 }
 0x11004a4f => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r16(0x10u32.wrapping_add(cpu.eax)) as u32; cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x11004d1a; continue; }
  pc = 0x11004a5e; continue;
 }
 0x11004a5e => {
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.esi.wrapping_mul(1))) as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.esi.wrapping_mul(1))) as u32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x5u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11004d0f; continue; }
  pc = 0x11004a80; continue;
 }
 0x11004a80 => {
  cpu.poll(); pc = cpu.r32(0x11004a87u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x11004a9f => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0xeeffaceu32); }
  if !cpu.zf { pc = 0x11004d0f; continue; }
  pc = 0x11004aae; continue;
 }
 0x11004aae => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { let v = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11004ac2); f_110048ca(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11004d0f; continue; }
  pc = 0x11004ad2; continue;
 }
 0x11004ad2 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x2cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x30u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  pc = 0x11004af2; continue;
 }
 0x11004af2 => {
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11004afd); f_11004354(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11004b09); f_1100476b(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u16 = cpu.r16(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x10u32.wrapping_add(cpu.eax), v); }
  { cpu.sub32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)), 0x3u32); }
  if !cpu.zf { pc = 0x11004b34; continue; }
  pc = 0x11004b1d; continue;
 }
 0x11004b1d => {
  { let v = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11004b31); f_110045a2(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  pc = 0x11004b34; continue;
 }
 0x11004b34 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edx)), 0x0u32); }
  if cpu.zf { pc = 0x11004bc4; continue; }
  pc = 0x11004b46; continue;
 }
 0x11004b46 => {
  cpu.push(0x11004b4b); f_11005a28(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = 0x2u32; cpu.w32(0x14u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x18u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.push(v); }
  cpu.push(0x11004b7a); f_11003917(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x44u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x11004b9c; continue; }
  pc = 0x11004b94; continue;
 }
 0x11004b94 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x46u32); cpu.ecx = v; }
  pc = 0x11004ba2; continue;
 }
 0x11004b9c => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  pc = 0x11004ba2; continue;
 }
 0x11004ba2 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.push(0x11004bbf); cpu.call(t);
  cpu.push(0x11004bc4); f_11005a50(cpu);
  pc = 0x11004bc4; continue;
 }
 0x11004bc4 => {
  { let v: u32 = 0x7bu32; cpu.eax = v; }
  { let v: u32 = 0x7bu32; cpu.ebx = v; }
  { let v: u32 = 0x7bu32; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  cpu.push(0x11004be0); f_11003910(cpu);
  pc = 0x11004d0f; continue;
 }
 0x11004be5 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edx)), 0xeeffaceu32); }
  if cpu.zf { pc = 0x11004d0f; continue; }
  pc = 0x11004bf4; continue;
 }
 0x11004bf4 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = 0xffffffccu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1102ab00u32, v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x7bu32; cpu.ecx = v; }
  { let v: u32 = 0x7bu32; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x1102ab00u32; cpu.ebx = v; }
  cpu.push(0x11004c37); f_11005bab(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x11004c5a; continue;
 }
 0x11004c3d => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edx)), 0xeeffaceu32); }
  if cpu.zf { pc = 0x11004d0f; continue; }
  pc = 0x11004c4c; continue;
 }
 0x11004c4c => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.eax = v; }
  pc = 0x11004c5a; continue;
 }
 0x11004c5a => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x11004c79; continue; }
  pc = 0x11004c5e; continue;
 }
 0x11004c5e => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.edx)), 0x1u8); }
  if cpu.zf { pc = 0x11004c72; continue; }
  pc = 0x11004c67; continue;
 }
 0x11004c67 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u16 = cpu.r16(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x10u32.wrapping_add(cpu.ecx), v); }
  pc = 0x11004c72; continue;
 }
 0x11004c72 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11004d1f; continue;
 }
 0x11004c79 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11004d0f; continue; }
  pc = 0x11004c81; continue;
 }
 0x11004c81 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), 0x0u32); }
  if cpu.zf { pc = 0x11004d07; continue; }
  pc = 0x11004ca5; continue;
 }
 0x11004ca5 => {
  cpu.push(0x11004caa); f_11005a28(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = 0xdu32; cpu.w32(0x14u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x34u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.push(0x11004d02); cpu.call(t);
  cpu.push(0x11004d07); f_11005a50(cpu);
  pc = 0x11004d07; continue;
 }
 0x11004d07 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.esi = v; }
  cpu.poll(); pc = 0x11004af2; continue;
 }
 0x11004d0f => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { cpu.poll(); pc = 0x11004a5e; continue; }
  pc = 0x11004d1a; continue;
 }
 0x11004d1a => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x11004d1f; continue;
 }
 0x11004d1f => {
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
pub fn f_11004a87(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11004a87); }
 let mut pc: u32 = 0x11004a87;
 loop { match pc {
 0x11004a5e => {
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.esi.wrapping_mul(1))) as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.esi.wrapping_mul(1))) as u32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi.wrapping_add(0x2u32); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x5u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11004d0f; continue; }
  pc = 0x11004a80; continue;
 }
 0x11004a80 => {
  cpu.poll(); pc = cpu.r32(0x11004a87u32.wrapping_add(cpu.ecx.wrapping_mul(4))); continue;
 }
 0x11004a87 => {
  { if (cpu.sf == cpu.of) { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; } }
  { let v: u32 = cpu.adc32(cpu.ebp, cpu.esp); cpu.ebp = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.sub32(cpu.eax, 0x9f11004cu32); }
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), (cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { if (cpu.sf == cpu.of) { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; } }
  { let v: u32 = cpu.adc32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), cpu.ecx); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.dec32(cpu.ebp); cpu.ebp = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x11004a9f; continue;
 }
 0x11004a9f => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0xeeffaceu32); }
  if !cpu.zf { pc = 0x11004d0f; continue; }
  pc = 0x11004aae; continue;
 }
 0x11004aae => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { let v = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11004ac2); f_110048ca(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11004d0f; continue; }
  pc = 0x11004ad2; continue;
 }
 0x11004ad2 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x2cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x30u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.esi = v; }
  pc = 0x11004af2; continue;
 }
 0x11004af2 => {
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11004afd); f_11004354(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11004b09); f_1100476b(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u16 = cpu.r16(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x10u32.wrapping_add(cpu.eax), v); }
  { cpu.sub32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)), 0x3u32); }
  if !cpu.zf { pc = 0x11004b34; continue; }
  pc = 0x11004b1d; continue;
 }
 0x11004b1d => {
  { let v = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11004b31); f_110045a2(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  pc = 0x11004b34; continue;
 }
 0x11004b34 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edx)), 0x0u32); }
  if cpu.zf { pc = 0x11004bc4; continue; }
  pc = 0x11004b46; continue;
 }
 0x11004b46 => {
  cpu.push(0x11004b4b); f_11005a28(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = 0x2u32; cpu.w32(0x14u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x18u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.push(v); }
  cpu.push(0x11004b7a); f_11003917(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x28u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x44u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x11004b9c; continue; }
  pc = 0x11004b94; continue;
 }
 0x11004b94 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x46u32); cpu.ecx = v; }
  pc = 0x11004ba2; continue;
 }
 0x11004b9c => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x40u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  pc = 0x11004ba2; continue;
 }
 0x11004ba2 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1cu32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.push(0x11004bbf); cpu.call(t);
  cpu.push(0x11004bc4); f_11005a50(cpu);
  pc = 0x11004bc4; continue;
 }
 0x11004bc4 => {
  { let v: u32 = 0x7bu32; cpu.eax = v; }
  { let v: u32 = 0x7bu32; cpu.ebx = v; }
  { let v: u32 = 0x7bu32; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  cpu.push(0x11004be0); f_11003910(cpu);
  pc = 0x11004d0f; continue;
 }
 0x11004be5 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edx)), 0xeeffaceu32); }
  if cpu.zf { pc = 0x11004d0f; continue; }
  pc = 0x11004bf4; continue;
 }
 0x11004bf4 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = 0xffffffccu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x18u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1102ab00u32, v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x7bu32; cpu.ecx = v; }
  { let v: u32 = 0x7bu32; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x1102ab00u32; cpu.ebx = v; }
  cpu.push(0x11004c37); f_11005bab(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  pc = 0x11004c5a; continue;
 }
 0x11004c3d => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edx)), 0xeeffaceu32); }
  if cpu.zf { pc = 0x11004d0f; continue; }
  pc = 0x11004c4c; continue;
 }
 0x11004c4c => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x14u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.eax = v; }
  pc = 0x11004c5a; continue;
 }
 0x11004c5a => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x11004c79; continue; }
  pc = 0x11004c5e; continue;
 }
 0x11004c5e => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.edx)), 0x1u8); }
  if cpu.zf { pc = 0x11004c72; continue; }
  pc = 0x11004c67; continue;
 }
 0x11004c67 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u16 = cpu.r16(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x10u32.wrapping_add(cpu.ecx), v); }
  pc = 0x11004c72; continue;
 }
 0x11004c72 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11004d1f; continue;
 }
 0x11004c79 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11004d0f; continue; }
  pc = 0x11004c81; continue;
 }
 0x11004c81 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.esi.wrapping_add(0x4u32); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), 0x0u32); }
  if cpu.zf { pc = 0x11004d07; continue; }
  pc = 0x11004ca5; continue;
 }
 0x11004ca5 => {
  cpu.push(0x11004caa); f_11005a28(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = 0xdu32; cpu.w32(0x14u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x34u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.push(0x11004d02); cpu.call(t);
  cpu.push(0x11004d07); f_11005a50(cpu);
  pc = 0x11004d07; continue;
 }
 0x11004d07 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.esi = v; }
  cpu.poll(); pc = 0x11004af2; continue;
 }
 0x11004d0f => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { cpu.poll(); pc = 0x11004a5e; continue; }
  pc = 0x11004d1a; continue;
 }
 0x11004d1a => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x11004d1f; continue;
 }
 0x11004d1f => {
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
pub fn f_11004d26(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11004d26); }
 let mut pc: u32 = 0x11004d26;
 loop { match pc {
 0x11004d26 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffe0u32); cpu.esp = v; }
  { let v: u32 = 0x110256ecu32; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  cpu.push(0x11004d3c); f_11005728(cpu);
  { let v: u16 = 0x8u16; cpu.w16(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = 0x14u16; cpu.w16(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.r16(0x2cu32.wrapping_add(cpu.ebx)) as u32; cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.r32(0x28u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11004d5c); f_11003eb6(cpu);
  { let v: u16 = 0x8u16; cpu.w16(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  pc = 0x11004d71; continue;
 }
 0x11004d71 => {
  { let v: u16 = 0x0u16; cpu.w16(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11004d83; continue;
 }
 0x11004d83 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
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
pub fn f_11004d67(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11004d67); }
 let mut pc: u32 = 0x11004d67;
 loop { match pc {
 0x11004d67 => {
  cpu.push(0x11004d6c); f_11005793(cpu);
  cpu.push(0x11004d71); f_11004473(cpu);
  { let v: u16 = 0x0u16; cpu.w16(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11004d83; continue;
 }
 0x11004d83 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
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
pub fn f_11004d79(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11004d79); }
 let mut pc: u32 = 0x11004d79;
 loop { match pc {
 0x11004d79 => {
  cpu.push(0x11004d7e); f_11005793(cpu);
  cpu.push(0x11004d83); f_11004473(cpu);
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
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
pub fn f_11004d94(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11004d94); }
 let mut pc: u32 = 0x11004d94;
 loop { match pc {
 0x11004d94 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x11004dcc; continue;
 }
 0x11004da5 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edi); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11004db2; continue; }
  pc = 0x11004db0; continue;
 }
 0x11004db0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x11004db2; continue;
 }
 0x11004db2 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.edx)), 0x2u8); }
  if cpu.zf { pc = 0x11004dcc; continue; }
  pc = 0x11004dba; continue;
 }
 0x11004dba => {
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11004dc7); f_11004dd9(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x11004dcc; continue;
 }
 0x11004dcc => {
  { let v: u32 = cpu.ebx.wrapping_sub(0xcu32); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.r32(0x10u32.wrapping_add(cpu.ebp))); }
  if !cpu.cf { cpu.poll(); pc = 0x11004da5; continue; }
  pc = 0x11004dd4; continue;
 }
 0x11004dd4 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11004dd9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11004dd9); }
 let mut pc: u32 = 0x11004dd9;
 loop { match pc {
 0x11004dd9 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffe8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11004df6; continue; }
  pc = 0x11004dee; continue;
 }
 0x11004dee => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x11004dfc; continue;
 }
 0x11004df6 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  pc = 0x11004dfc; continue;
 }
 0x11004dfc => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x11004e04; continue; }
  pc = 0x11004e00; continue;
 }
 0x11004e00 => {
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11004e1a; continue; }
  pc = 0x11004e04; continue;
 }
 0x11004e04 => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11004e12); f_11004d26(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x11004f78; continue;
 }
 0x11004e1a => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r16(0x12u32.wrapping_add(cpu.edx)) as u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11004e6e; continue; }
  pc = 0x11004e32; continue;
 }
 0x11004e32 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x11004e6e; continue; }
  pc = 0x11004e3b; continue;
 }
 0x11004e3b => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.edx)), 0x2u8); }
  if cpu.zf { pc = 0x11004e68; continue; }
  pc = 0x11004e41; continue;
 }
 0x11004e41 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11004e66; continue; }
  pc = 0x11004e48; continue;
 }
 0x11004e48 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xcu32); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11004e5e); f_11004d94(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  pc = 0x11004f78; continue;
 }
 0x11004e66 => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  pc = 0x11004e68; continue;
 }
 0x11004e68 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)).wrapping_add(0xcu32); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x11004e32; continue;
 }
 0x11004e6e => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r16(0x10u32.wrapping_add(cpu.ecx)) as u32; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11004e7b; continue;
 }
 0x11004e7b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x11004ed0; continue; }
  pc = 0x11004e81; continue;
 }
 0x11004e81 => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.edx)), 0x2u8); }
  if cpu.zf { pc = 0x11004ecb; continue; }
  pc = 0x11004e87; continue;
 }
 0x11004e87 => {
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11004ec9; continue; }
  pc = 0x11004e8e; continue;
 }
 0x11004e8e => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.edi.wrapping_add(0xcu32); cpu.edi = v; }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11004ea1); f_11004d94(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11004f78; continue; }
  pc = 0x11004eae; continue;
 }
 0x11004eae => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11004ec1); f_11004d94(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  pc = 0x11004f78; continue;
 }
 0x11004ec9 => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  pc = 0x11004ecb; continue;
 }
 0x11004ecb => {
  { let v: u32 = cpu.edi.wrapping_add(0xcu32); cpu.edi = v; }
  cpu.poll(); pc = 0x11004e7b; continue;
 }
 0x11004ed0 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r16(0x2eu32.wrapping_add(cpu.edx)) as u32; cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11004edd; continue;
 }
 0x11004edd => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { cpu.and8(cpu.r8(0x5u32.wrapping_add(cpu.edx)), 0x4u8); }
  if cpu.zf { pc = 0x11004ef5; continue; }
  pc = 0x11004eec; continue;
 }
 0x11004eec => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  pc = 0x11004ef5; continue;
 }
 0x11004ef5 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edx)); cpu.edx = v; }
  { let v: u32 = cpu.imul2_32(cpu.edx, cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp))); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (cpu.cf || cpu.zf) { pc = 0x11004f04; continue; }
  pc = 0x11004f00; continue;
 }
 0x11004f00 => {
  { let v: u32 = cpu.eax.wrapping_sub(cpu.edx); cpu.eax = v; }
  pc = 0x11004f70; continue;
 }
 0x11004f04 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0x4u32.wrapping_add(cpu.ebx))); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)), 0x1u32); }
  if (cpu.cf || cpu.zf) { pc = 0x11004f24; continue; }
  pc = 0x11004f15; continue;
 }
 0x11004f15 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11004f1f); f_11004f7f(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x11004f34; continue;
 }
 0x11004f24 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11004f31); f_11004dd9(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  pc = 0x11004f34; continue;
 }
 0x11004f34 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(0x8u32); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp))); }
  if !cpu.cf { cpu.poll(); pc = 0x11004f04; continue; }
  pc = 0x11004f3e; continue;
 }
 0x11004f3e => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11004f4f); f_11004d94(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x18u32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11004f78; continue; }
  pc = 0x11004f58; continue;
 }
 0x11004f58 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11004f6b); f_11004d94(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x18u32); cpu.esp = v; }
  pc = 0x11004f78; continue;
 }
 0x11004f70 => {
  { let v: u32 = cpu.ebx.wrapping_add(0x8u32); cpu.ebx = v; }
  cpu.poll(); pc = 0x11004edd; continue;
 }
 0x11004f78 => {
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
pub fn f_11004f7f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11004f7f); }
 let mut pc: u32 = 0x11004f7f;
 loop { match pc {
 0x11004f7f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  if !cpu.zf { pc = 0x11004fa1; continue; }
  pc = 0x11004f9c; continue;
 }
 0x11004f9c => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.imul2_32(cpu.ecx, cpu.eax); cpu.ecx = v; }
  pc = 0x11004fa1; continue;
 }
 0x11004fa1 => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v = cpu.edi; cpu.div32(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.edi; cpu.imul32(v); }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.imul2_32(cpu.edx, cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.edx = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.edx); cpu.esi = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x11004fe1; continue; }
  pc = 0x11004fbd; continue;
 }
 0x11004fbd => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11004fca); f_11004dd9(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  pc = 0x11004fe1; continue;
 }
 0x11004fcf => {
  { let v: u32 = cpu.esi.wrapping_sub(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.esi = v; }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11004fde); f_11004dd9(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  pc = 0x11004fe1; continue;
 }
 0x11004fe1 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)).wrapping_add(0xffffffffu32); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { cpu.poll(); pc = 0x11004fcf; continue; }
  pc = 0x11004fec; continue;
 }
 0x11004fec => {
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
pub fn f_11004ff2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11004ff2); }
 let mut pc: u32 = 0x11004ff2;
 loop { match pc {
 0x11004ff2 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx & 0x50u32; cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x50u32); }
  if cpu.zf { pc = 0x1100500e; continue; }
  pc = 0x11005009; continue;
 }
 0x11005009 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1100500e => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.eax)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x11005019; continue; }
  pc = 0x11005014; continue;
 }
 0x11005014 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11005019 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax))); cpu.edx = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005030(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005030); }
 let mut pc: u32 = 0x11005030;
 loop { match pc {
 0x11005030 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffe8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x1100504b; continue; }
  pc = 0x11005044; continue;
 }
 0x11005044 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11005298; continue;
 }
 0x1100504b => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.edi = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.eax)), 0x20u8); }
  if cpu.zf { pc = 0x11005074; continue; }
  pc = 0x11005069; continue;
 }
 0x11005069 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  pc = 0x11005074; continue;
 }
 0x11005074 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x5u32.wrapping_add(cpu.eax)), 0x1u8); }
  if cpu.zf { pc = 0x1100508a; continue; }
  pc = 0x1100507d; continue;
 }
 0x1100507d => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  pc = 0x11005298; continue;
 }
 0x1100508a => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x110050ae; continue; }
  pc = 0x1100508e; continue;
 }
 0x1100508e => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x3u32); }
  if !cpu.zf { pc = 0x110050a7; continue; }
  pc = 0x1100509c; continue;
 }
 0x1100509c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11005151; continue;
 }
 0x110050a7 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11005298; continue;
 }
 0x110050ae => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  pc = 0x110050b1; continue;
 }
 0x110050b1 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if !cpu.zf { pc = 0x110050be; continue; }
  pc = 0x110050b6; continue;
 }
 0x110050b6 => {
  { let v: u32 = cpu.ebx.wrapping_sub(0xcu32); cpu.ebx = v; }
  pc = 0x11005151; continue;
 }
 0x110050be => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1u32; cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.edx)), 0x10u8); }
  if cpu.zf { pc = 0x11005130; continue; }
  pc = 0x110050d1; continue;
 }
 0x110050d1 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.ecx)), 0x2u8); }
  if cpu.zf { pc = 0x11005130; continue; }
  pc = 0x110050e3; continue;
 }
 0x110050e3 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.edx)), 0x20u8); }
  if cpu.zf { pc = 0x11005130; continue; }
  pc = 0x110050ec; continue;
 }
 0x110050ec => {
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.ebx)), 0x8u8); }
  if cpu.zf { pc = 0x11005130; continue; }
  pc = 0x110050f2; continue;
 }
 0x110050f2 => {
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.ebx)), 0x4u8); }
  if cpu.zf { pc = 0x11005103; continue; }
  pc = 0x110050f8; continue;
 }
 0x110050f8 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x8u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11005109; continue;
 }
 0x11005103 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11005109; continue;
 }
 0x11005109 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.ebx)), 0x40u8); }
  if cpu.zf { pc = 0x1100511b; continue; }
  pc = 0x11005117; continue;
 }
 0x11005117 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)).wrapping_add(0x4u32); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1100511b; continue;
 }
 0x1100511b => {
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11005127); f_11004ff2(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x11005130; continue;
 }
 0x11005130 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.and8(cpu.r8(0x5u32.wrapping_add(cpu.edx)), 0x4u8); }
  if cpu.zf { pc = 0x1100513f; continue; }
  pc = 0x11005139; continue;
 }
 0x11005139 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x1100513f; continue;
 }
 0x1100513f => {
  { let v: u32 = cpu.imul2_32(cpu.esi, cpu.r32(0x20u32.wrapping_add(cpu.eax))); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.esi); }
  if (cpu.cf || cpu.zf) { pc = 0x11005151; continue; }
  pc = 0x11005147; continue;
 }
 0x11005147 => {
  { let v: u32 = cpu.edi.wrapping_sub(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0xcu32); cpu.ebx = v; }
  cpu.poll(); pc = 0x110050b1; continue;
 }
 0x11005151 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.and32(cpu.esi, 0x4u32); }
  if cpu.zf { pc = 0x1100516c; continue; }
  pc = 0x11005161; continue;
 }
 0x11005161 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x8u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11005172; continue;
 }
 0x1100516c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11005172; continue;
 }
 0x11005172 => {
  { cpu.and32(cpu.esi, 0x11u32); }
  if cpu.zf { pc = 0x110051cb; continue; }
  pc = 0x1100517a; continue;
 }
 0x1100517a => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax & 0x48u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, 0x40u32); }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x1100519f; continue; }
  pc = 0x1100519b; continue;
 }
 0x1100519b => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)).wrapping_add(0x4u32); cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1100519f; continue;
 }
 0x1100519f => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.edx)), 0x2u8); }
  if cpu.zf { pc = 0x110051cb; continue; }
  pc = 0x110051a8; continue;
 }
 0x110051a8 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ecx)), 0x20u8); }
  if cpu.zf { pc = 0x110051cb; continue; }
  pc = 0x110051b1; continue;
 }
 0x110051b1 => {
  { cpu.and32(cpu.esi, 0x8u32); }
  if cpu.zf { pc = 0x110051cb; continue; }
  pc = 0x110051b9; continue;
 }
 0x110051b9 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x110051c5); f_11004ff2(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x110051cb; continue;
 }
 0x110051cb => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x11005202; continue; }
  pc = 0x110051d1; continue;
 }
 0x110051d1 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.and8(cpu.r8(0x5u32.wrapping_add(cpu.edx)), 0x4u8); }
  if cpu.zf { pc = 0x110051ee; continue; }
  pc = 0x110051da; continue;
 }
 0x110051da => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x110051e9); f_11004f7f(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x11005202; continue;
 }
 0x110051ee => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x110051ff); f_11004dd9(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  pc = 0x11005202; continue;
 }
 0x11005202 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x3u32); }
  if !cpu.zf { pc = 0x11005286; continue; }
  pc = 0x1100520c; continue;
 }
 0x1100520c => {
  { let v: u32 = cpu.esi & 0x48u32; cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x48u32); }
  if !cpu.zf { pc = 0x11005218; continue; }
  pc = 0x11005214; continue;
 }
 0x11005214 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)).wrapping_sub(0x4u32); cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11005218; continue;
 }
 0x11005218 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x5u32.wrapping_add(cpu.eax)), 0x4u8); }
  if cpu.zf { pc = 0x11005259; continue; }
  pc = 0x11005221; continue;
 }
 0x11005221 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.eax)), 0x0u32); }
  if cpu.zf { pc = 0x1100524e; continue; }
  pc = 0x11005233; continue;
 }
 0x11005233 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r16(0x1au32.wrapping_add(cpu.edx)) as u32; cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.push(v); }
  { let v = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11005249); f_11003f78(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x11005286; continue;
 }
 0x1100524e => {
  { let v = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11005256); f_11018ce0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11005286; continue;
 }
 0x11005259 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.edx)), 0x0u32); }
  if cpu.zf { pc = 0x1100527d; continue; }
  pc = 0x11005262; continue;
 }
 0x11005262 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r16(0x18u32.wrapping_add(cpu.ecx)) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.edx)); cpu.push(v); }
  { let v = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11005278); f_11003f78(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x11005286; continue;
 }
 0x1100527d => {
  { let v = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11005285); f_11018cd0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11005286; continue;
 }
 0x11005286 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0xfffffff4u32); cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x8u32.wrapping_add(cpu.ebp))); }
  if (!cpu.cf && !cpu.zf) { cpu.poll(); pc = 0x11005151; continue; }
  pc = 0x11005296; continue;
 }
 0x11005296 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11005298; continue;
 }
 0x11005298 => {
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
pub fn f_11005100(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005100); }
 let mut pc: u32 = 0x11005100;
 loop { match pc {
 0x110050b1 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if !cpu.zf { pc = 0x110050be; continue; }
  pc = 0x110050b6; continue;
 }
 0x110050b6 => {
  { let v: u32 = cpu.ebx.wrapping_sub(0xcu32); cpu.ebx = v; }
  pc = 0x11005151; continue;
 }
 0x110050be => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1u32; cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.edx)), 0x10u8); }
  if cpu.zf { pc = 0x11005130; continue; }
  pc = 0x110050d1; continue;
 }
 0x110050d1 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.ecx)), 0x2u8); }
  if cpu.zf { pc = 0x11005130; continue; }
  pc = 0x110050e3; continue;
 }
 0x110050e3 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.edx)), 0x20u8); }
  if cpu.zf { pc = 0x11005130; continue; }
  pc = 0x110050ec; continue;
 }
 0x110050ec => {
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.ebx)), 0x8u8); }
  if cpu.zf { pc = 0x11005130; continue; }
  pc = 0x110050f2; continue;
 }
 0x110050f2 => {
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.ebx)), 0x4u8); }
  if cpu.zf { pc = 0x11005103; continue; }
  pc = 0x110050f8; continue;
 }
 0x110050f8 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x8u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11005109; continue;
 }
 0x11005100 => {
  cpu.unimplemented(0x11005100, "Hlt");
  pc = 0x11005109; continue;
 }
 0x11005103 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11005109; continue;
 }
 0x11005109 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.ebx)), 0x40u8); }
  if cpu.zf { pc = 0x1100511b; continue; }
  pc = 0x11005117; continue;
 }
 0x11005117 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)).wrapping_add(0x4u32); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1100511b; continue;
 }
 0x1100511b => {
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11005127); f_11004ff2(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x11005130; continue;
 }
 0x11005130 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.and8(cpu.r8(0x5u32.wrapping_add(cpu.edx)), 0x4u8); }
  if cpu.zf { pc = 0x1100513f; continue; }
  pc = 0x11005139; continue;
 }
 0x11005139 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x1100513f; continue;
 }
 0x1100513f => {
  { let v: u32 = cpu.imul2_32(cpu.esi, cpu.r32(0x20u32.wrapping_add(cpu.eax))); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.esi); }
  if (cpu.cf || cpu.zf) { pc = 0x11005151; continue; }
  pc = 0x11005147; continue;
 }
 0x11005147 => {
  { let v: u32 = cpu.edi.wrapping_sub(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0xcu32); cpu.ebx = v; }
  cpu.poll(); pc = 0x110050b1; continue;
 }
 0x11005151 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.and32(cpu.esi, 0x4u32); }
  if cpu.zf { pc = 0x1100516c; continue; }
  pc = 0x11005161; continue;
 }
 0x11005161 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x8u32.wrapping_add(cpu.ebx))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11005172; continue;
 }
 0x1100516c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11005172; continue;
 }
 0x11005172 => {
  { cpu.and32(cpu.esi, 0x11u32); }
  if cpu.zf { pc = 0x110051cb; continue; }
  pc = 0x1100517a; continue;
 }
 0x1100517a => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax & 0x48u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, 0x40u32); }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x1100519f; continue; }
  pc = 0x1100519b; continue;
 }
 0x1100519b => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)).wrapping_add(0x4u32); cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1100519f; continue;
 }
 0x1100519f => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.and8(cpu.r8(0x4u32.wrapping_add(cpu.edx)), 0x2u8); }
  if cpu.zf { pc = 0x110051cb; continue; }
  pc = 0x110051a8; continue;
 }
 0x110051a8 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ecx)), 0x20u8); }
  if cpu.zf { pc = 0x110051cb; continue; }
  pc = 0x110051b1; continue;
 }
 0x110051b1 => {
  { cpu.and32(cpu.esi, 0x8u32); }
  if cpu.zf { pc = 0x110051cb; continue; }
  pc = 0x110051b9; continue;
 }
 0x110051b9 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x110051c5); f_11004ff2(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x110051cb; continue;
 }
 0x110051cb => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x11005202; continue; }
  pc = 0x110051d1; continue;
 }
 0x110051d1 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.and8(cpu.r8(0x5u32.wrapping_add(cpu.edx)), 0x4u8); }
  if cpu.zf { pc = 0x110051ee; continue; }
  pc = 0x110051da; continue;
 }
 0x110051da => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x110051e9); f_11004f7f(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  pc = 0x11005202; continue;
 }
 0x110051ee => {
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x110051ff); f_11004dd9(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x14u32); cpu.esp = v; }
  pc = 0x11005202; continue;
 }
 0x11005202 => {
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x3u32; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x3u32); }
  if !cpu.zf { pc = 0x11005286; continue; }
  pc = 0x1100520c; continue;
 }
 0x1100520c => {
  { let v: u32 = cpu.esi & 0x48u32; cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0x48u32); }
  if !cpu.zf { pc = 0x11005218; continue; }
  pc = 0x11005214; continue;
 }
 0x11005214 => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)).wrapping_sub(0x4u32); cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11005218; continue;
 }
 0x11005218 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and8(cpu.r8(0x5u32.wrapping_add(cpu.eax)), 0x4u8); }
  if cpu.zf { pc = 0x11005259; continue; }
  pc = 0x11005221; continue;
 }
 0x11005221 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.eax)), 0x0u32); }
  if cpu.zf { pc = 0x1100524e; continue; }
  pc = 0x11005233; continue;
 }
 0x11005233 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r16(0x1au32.wrapping_add(cpu.edx)) as u32; cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.eax)); cpu.push(v); }
  { let v = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11005249); f_11003f78(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x11005286; continue;
 }
 0x1100524e => {
  { let v = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11005256); f_11018ce0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11005286; continue;
 }
 0x11005259 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.edx)), 0x0u32); }
  if cpu.zf { pc = 0x1100527d; continue; }
  pc = 0x11005262; continue;
 }
 0x11005262 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r16(0x18u32.wrapping_add(cpu.ecx)) as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.edx)); cpu.push(v); }
  { let v = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11005278); f_11003f78(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x11005286; continue;
 }
 0x1100527d => {
  { let v = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x11005285); f_11018cd0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11005286; continue;
 }
 0x11005286 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0xfffffff4u32); cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x8u32.wrapping_add(cpu.ebp))); }
  if (!cpu.cf && !cpu.zf) { cpu.poll(); pc = 0x11005151; continue; }
  pc = 0x11005296; continue;
 }
 0x11005296 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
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
pub fn f_1100529f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100529f); }
 let mut pc: u32 = 0x1100529f;
 loop { match pc {
 0x1100529f => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0xffffffffu32); }
  if !cpu.zf { pc = 0x110052b1; continue; }
  pc = 0x110052ab; continue;
 }
 0x110052ab => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110052b1 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.sub16(cpu.r16(0x0u32.wrapping_add(cpu.edx)), 0x25ffu16); }
  if !cpu.zf { pc = 0x110052cc; continue; }
  pc = 0x110052bb; continue;
 }
 0x110052bb => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xfffffff8u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  pc = 0x110052d2; continue;
 }
 0x110052cc => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xfffffff8u32); cpu.eax = v; }
  pc = 0x110052d2; continue;
 }
 0x110052d2 => {
  { let v = 0x8u32; cpu.push(v); }
  { let v = 0x11025715u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110052df); f_11003018(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110052ec; continue; }
  pc = 0x110052e6; continue;
 }
 0x110052e6 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110052ec => {
  { let v: u32 = cpu.r16(0x10u32.wrapping_add(cpu.ebx)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110052f3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110052f3); }
 let mut pc: u32 = 0x110052f3;
 loop { match pc {
 0x110052f3 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.edx)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005300(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005300); }
 let mut pc: u32 = 0x11005300;
 loop { match pc {
 0x11005300 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1100530d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100530d); }
 let mut pc: u32 = 0x1100530d;
 loop { match pc {
 0x1100530d => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1100531a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100531a); }
 let mut pc: u32 = 0x1100531a;
 loop { match pc {
 0x1100531a => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0x1102572cu32; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x11005690u32; cpu.push(v); }
  cpu.push(0x11005347); f_110042d6(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x20u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005350(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005350); }
 let mut pc: u32 = 0x11005350;
 loop { match pc {
 0x11005350 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005358(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005358); }
 let mut pc: u32 = 0x11005358;
 loop { match pc {
 0x11005358 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11005375; continue; }
  pc = 0x11005362; continue;
 }
 0x11005362 => {
  { let v: u32 = 0x1102572cu32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if cpu.zf { pc = 0x11005375; continue; }
  pc = 0x1100536e; continue;
 }
 0x1100536e => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11005374); f_11018cd0(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11005375; continue;
 }
 0x11005375 => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005377(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005377); }
 let mut pc: u32 = 0x11005377;
 loop { match pc {
 0x11005377 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(v); }
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.push(v); }
  cpu.push(0x1100538c); f_11003a82(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = (!cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.and32(cpu.eax, 0x1u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1100539a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100539a); }
 let mut pc: u32 = 0x1100539a;
 loop { match pc {
 0x1100539a => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110053aa); f_11005377(cpu);
  { let v: u32 = (cpu.eax as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  { let v: u32 = cpu.sbb32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.neg32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110053ba(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110053ba); }
 let mut pc: u32 = 0x110053ba;
 loop { match pc {
 0x110053ba => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if !cpu.zf { pc = 0x110053cf; continue; }
  pc = 0x110053cb; continue;
 }
 0x110053cb => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x110053ff; continue;
 }
 0x110053cf => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.esi)), 0x0u32); }
  if !cpu.zf { pc = 0x110053d9; continue; }
  pc = 0x110053d5; continue;
 }
 0x110053d5 => {
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x110053ff; continue;
 }
 0x110053d9 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r16(0x6u32.wrapping_add(cpu.edx)) as u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.r32(0x4u32.wrapping_add(cpu.esi))); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r16(0x6u32.wrapping_add(cpu.eax)) as u32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0x4u32.wrapping_add(cpu.ebx))); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110053f4); f_11002ee4(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.and32(cpu.eax, 0x1u32); cpu.eax = v; }
  pc = 0x110053ff; continue;
 }
 0x110053ff => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005403(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005403); }
 let mut pc: u32 = 0x11005403;
 loop { match pc {
 0x11005403 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.push(v); }
  cpu.push(0x11005411); f_11003917(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005414(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005414); }
 let mut pc: u32 = 0x11005414;
 loop { match pc {
 0x11005414 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x11005443; continue; }
  pc = 0x11005425; continue;
 }
 0x11005425 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x1102ab04u32; cpu.push(v); }
  { let v = 0x110056a7u32; cpu.push(v); }
  cpu.push(0x11005440); f_110042d6(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  pc = 0x11005443; continue;
 }
 0x11005443 => {
  { let v: u32 = cpu.sub32(cpu.ebx, cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx))); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005452(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005452); }
 let mut pc: u32 = 0x11005452;
 loop { match pc {
 0x11005452 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffe8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0x1cu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11005489; continue; }
  pc = 0x11005470; continue;
 }
 0x11005470 => {
  { let v = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1100547b); f_11003a82(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11005489; continue; }
  pc = 0x11005482; continue;
 }
 0x11005482 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x110055c4; continue;
 }
 0x11005489 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.edx)), 0x4u8); }
  if !cpu.zf { pc = 0x11005499; continue; }
  pc = 0x11005492; continue;
 }
 0x11005492 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x110055c4; continue;
 }
 0x11005499 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r16(0x12u32.wrapping_add(cpu.ecx)) as u32; cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.ebx = v; }
  pc = 0x110054a8; continue;
 }
 0x110054a8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x11005596; continue; }
  pc = 0x110054b2; continue;
 }
 0x110054b2 => {
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.ebx)), 0x8u8); }
  if !cpu.zf { pc = 0x1100558e; continue; }
  pc = 0x110054bc; continue;
 }
 0x110054bc => {
  { cpu.sub32(cpu.r32(0x24u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x110054cd; continue; }
  pc = 0x110054c2; continue;
 }
 0x110054c2 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x3u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x3u32); }
  if cpu.zf { pc = 0x110054d1; continue; }
  pc = 0x110054cd; continue;
 }
 0x110054cd => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x110054d6; continue;
 }
 0x110054d1 => {
  { let v: u32 = 0x1u32; cpu.edx = v; }
  pc = 0x110054d6; continue;
 }
 0x110054d6 => {
  { let v: u32 = cpu.edx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x4u32.wrapping_add(cpu.ebx))); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { cpu.and8(cpu.r8(0x8u32.wrapping_add(cpu.ebx)), 0x4u8); }
  if cpu.zf { pc = 0x110054f0; continue; }
  pc = 0x110054eb; continue;
 }
 0x110054eb => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110054f0; continue;
 }
 0x110054f0 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x110054f9); f_11003a82(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1100553b; continue; }
  pc = 0x11005500; continue;
 }
 0x11005500 => {
  { cpu.and8(cpu.r8(0xcu32.wrapping_add(cpu.edi)), 0x4u8); }
  if cpu.zf { pc = 0x1100558e; continue; }
  pc = 0x1100550a; continue;
 }
 0x1100550a => {
  { let v = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11005526); f_11005452(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x24u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1100558e; continue; }
  pc = 0x1100552d; continue;
 }
 0x1100552d => {
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x1100556f; continue;
 }
 0x1100553b => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1100554a; continue; }
  pc = 0x11005541; continue;
 }
 0x11005541 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x10u32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { pc = 0x1100558e; continue; }
  pc = 0x11005546; continue;
 }
 0x11005546 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x110055c4; continue;
 }
 0x1100554a => {
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1100556f; continue; }
  pc = 0x11005550; continue;
 }
 0x11005550 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11005568); f_11005452(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x24u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1100558e; continue; }
  pc = 0x1100556f; continue;
 }
 0x1100556f => {
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11005582; continue; }
  pc = 0x11005575; continue;
 }
 0x11005575 => {
  { cpu.sub32(cpu.esi, cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { pc = 0x11005582; continue; }
  pc = 0x1100557a; continue;
 }
 0x1100557a => {
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)) | cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1100558e; continue;
 }
 0x11005582 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1100558e; continue;
 }
 0x1100558e => {
  { let v: u32 = cpu.ebx.wrapping_add(0xcu32); cpu.ebx = v; }
  cpu.poll(); pc = 0x110054a8; continue;
 }
 0x11005596 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x110055ae; continue; }
  pc = 0x1100559c; continue;
 }
 0x1100559c => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r16(0x10u32.wrapping_add(cpu.eax)) as u32; cpu.ebx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.ebx = v; }
  cpu.poll(); pc = 0x110054a8; continue;
 }
 0x110055ae => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x1u32); }
  if cpu.zf { pc = 0x110055c1; continue; }
  pc = 0x110055bc; continue;
 }
 0x110055bc => {
  { let v: u32 = cpu.xor32(cpu.ecx, cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110055c1; continue;
 }
 0x110055c1 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x110055c4; continue;
 }
 0x110055c4 => {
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
pub fn f_110055cb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110055cb); }
 let mut pc: u32 = 0x110055cb;
 loop { match pc {
 0x110055cb => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  if cpu.zf { pc = 0x11005663; continue; }
  pc = 0x110055e6; continue;
 }
 0x110055e6 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax))); cpu.edi = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax))); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.ebp)), 0x0u32); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.eax)); cpu.ebx = v; }
  if !cpu.zf { pc = 0x110055ff; continue; }
  pc = 0x110055f8; continue;
 }
 0x110055f8 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x11005689; continue;
 }
 0x110055ff => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11005606); f_11003a82(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11005611; continue; }
  pc = 0x1100560d; continue;
 }
 0x1100560d => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x11005689; continue;
 }
 0x11005611 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  cpu.push(0x1100561a); f_11003a82(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11005640; continue; }
  pc = 0x11005621; continue;
 }
 0x11005621 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11005639); f_11005452(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x24u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11005689; continue; }
  pc = 0x11005640; continue;
 }
 0x11005640 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11005656); f_11005452(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x24u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11005663; continue; }
  pc = 0x1100565d; continue;
 }
 0x1100565d => {
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x11005689; continue; }
  pc = 0x11005663; continue;
 }
 0x11005663 => {
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x11005687; continue; }
  pc = 0x11005669; continue;
 }
 0x11005669 => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x1102ab05u32; cpu.push(v); }
  { let v = 0x110056c3u32; cpu.push(v); }
  cpu.push(0x11005684); f_110042d6(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x20u32); cpu.esp = v; }
  pc = 0x11005687; continue;
 }
 0x11005687 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11005689; continue;
 }
 0x11005689 => {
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
pub fn f_11005690(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005690); }
 let mut pc: u32 = 0x11005690;
 loop { match pc {
 0x11005690 => {
  { let v: u8 = (cpu.eax as u8).wrapping_add(0x0u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.adc8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.or8((cpu.eax as u8), 0x0u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v = cpu.fi16(cpu.st(0)); cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.adc32(cpu.r32(0x70u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(2))), cpu.esi); cpu.w32(0x70u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(2)), v); }
  { let v: u32 = cpu.imul2_32(cpu.r32(0x66u32.wrapping_add(cpu.esi)), 0x2a206fu32); cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.adc8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.call(0x110056af); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110056c3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110056c3); }
 let mut pc: u32 = 0x110056c3;
 loop { match pc {
 0x110056c3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.adc8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.call(0x110056cb); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110056df(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110056df); }
 let mut pc: u32 = 0x110056df;
 loop { match pc {
 0x110056df => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) | (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x0u32.wrapping_add(cpu.eax))); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) ^ (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  if !cpu.cf { pc = 0x110056ed; continue; }
  pc = 0x110056ed; continue;
 }
 0x110056ed => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { cpu.sub8((cpu.eax as u8), 0x0u8); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x53u32.wrapping_add(cpu.eax)).wrapping_add((cpu.ebx as u8)); cpu.w8(0x53u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)).wrapping_add((cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)).wrapping_add(cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.esp); cpu.esp = v; }
  { let v: u8 = cpu.r8(0x70u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(2))).wrapping_add(((cpu.edx >> 8) as u8)); cpu.w8(0x70u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edi.wrapping_mul(2)), v); }
  { let v: u32 = cpu.imul2_32(cpu.r32(0x66u32.wrapping_add(cpu.esi)), 0x6fu32); cpu.ebp = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)).wrapping_add((cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), (cpu.eax as u8)); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  f_11005728(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005728(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005728); }
 let mut pc: u32 = 0x11005728;
 loop { match pc {
 0x11005728 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ebp; cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.ebx, cpu.r32(0x4u32.wrapping_add(cpu.eax))); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.esp); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0x11004917u32; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x10u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x12u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x1102ab0cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x1cu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005768(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005768); }
 let mut pc: u32 = 0x11005768;
 loop { match pc {
 0x11005768 => {
  cpu.push(0x1100576d); f_11019f14(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005793(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005793); }
 let mut pc: u32 = 0x11005793;
 loop { match pc {
 0x11005793 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffe0u32); cpu.esp = v; }
  { let v: u32 = 0x11025800u32; cpu.eax = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x110057a6); f_11005728(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x0u32); }
  if cpu.zf { pc = 0x1100580f; continue; }
  pc = 0x110057b8; continue;
 }
 0x110057b8 => {
  { cpu.sub32(cpu.r32(0x11025614u32), 0x0u32); }
  if !cpu.zf { pc = 0x1100580f; continue; }
  pc = 0x110057c1; continue;
 }
 0x110057c1 => {
  cpu.push(0x110057c6); f_11005a28(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = 0x5u32; cpu.w32(0x14u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x18u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.push(0x11005803); cpu.call(t);
  cpu.push(0x11005808); f_11005a50(cpu);
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x11025614u32, v); }
  pc = 0x1100580f; continue;
 }
 0x1100580f => {
  cpu.push(0x11005814); f_11005c34(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u16 = 0x8u16; cpu.w16(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  let t = cpu.eax; cpu.push(0x11005829); cpu.call(t);
  { let v: u16 = 0x0u16; cpu.w16(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11005836; continue;
 }
 0x11005836 => {
  cpu.push(0x1100583b); f_11019f14(cpu);
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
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
pub fn f_11005831(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005831); }
 let mut pc: u32 = 0x11005831;
 loop { match pc {
 0x11005831 => {
  cpu.push(0x11005836); f_11004473(cpu);
  cpu.push(0x1100583b); f_11019f14(cpu);
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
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
pub fn f_1100584c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100584c); }
 let mut pc: u32 = 0x1100584c;
 loop { match pc {
 0x1100584c => {
  cpu.push(0x11005851); f_11005793(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005877(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005877); }
 let mut pc: u32 = 0x11005877;
 loop { match pc {
 0x11005877 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), 0x0u32); }
  if cpu.zf { pc = 0x110058d7; continue; }
  pc = 0x11005888; continue;
 }
 0x11005888 => {
  cpu.push(0x1100588d); f_11005a28(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = 0x4u32; cpu.w32(0x14u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x18u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x1u32; cpu.w32(0x11025614u32, v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.push(0x110058d2); cpu.call(t);
  cpu.push(0x110058d7); f_11005a50(cpu);
  pc = 0x110058d7; continue;
 }
 0x110058d7 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  let t = cpu.eax; cpu.push(0x110058e5); cpu.call(t);
  cpu.push(0x110058ea); f_11019f14(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110058eb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110058eb); }
 let mut pc: u32 = 0x110058eb;
 loop { match pc {
 0x110058eb => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110058f9; continue; }
  pc = 0x110058f5; continue;
 }
 0x110058f5 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110058f9 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.eax = v; }
  { let v: u32 = cpu.sub32(cpu.eax, cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1100590a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100590a); }
 let mut pc: u32 = 0x1100590a;
 loop { match pc {
 0x1100590a => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u8 = (!cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x1u32; cpu.eax = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  if cpu.zf { pc = 0x11005934; continue; }
  pc = 0x11005924; continue;
 }
 0x11005924 => {
  { let v: u32 = 0x11005768u32; cpu.w32(0x14u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0x1100584cu32; cpu.w32(0x18u32.wrapping_add(cpu.ebx), v); }
  pc = 0x11005988; continue;
 }
 0x11005934 => {
  { cpu.sub8(cpu.r8(0x11025058u32), 0x0u8); }
  if cpu.zf { pc = 0x11005977; continue; }
  pc = 0x1100593d; continue;
 }
 0x1100593d => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x11005946); f_110240e9(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11005957; continue; }
  pc = 0x1100594a; continue;
 }
 0x1100594a => {
  { let v = 0x11025890u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11005955); f_110240f5(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x11005957; continue;
 }
 0x11005957 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x11005977; continue; }
  pc = 0x1100595b; continue;
 }
 0x1100595b => {
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.edi; cpu.push(0x11005961); cpu.call(t);
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 0x82727349u32); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  if cpu.cf { pc = 0x11005977; continue; }
  pc = 0x1100596b; continue;
 }
 0x1100596b => {
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 0x82727359u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11005977; continue; }
  pc = 0x11005974; continue;
 }
 0x11005974 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  pc = 0x11005977; continue;
 }
 0x11005977 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x11005988; continue; }
  pc = 0x1100597b; continue;
 }
 0x1100597b => {
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11005984); f_110059ec(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  pc = 0x11005988; continue;
 }
 0x11005988 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.eax), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110059b6; continue; }
  pc = 0x11005995; continue;
 }
 0x11005995 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = 0x11025828u32; cpu.w32(0xcu32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = 0x11025818u32; cpu.w32(0x10u32.wrapping_add(cpu.edx), v); }
  pc = 0x110059b6; continue;
 }
 0x110059b6 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x110059ca; continue; }
  pc = 0x110059ba; continue;
 }
 0x110059ba => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xfffffffcu32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x1102ab0cu32, v); }
  pc = 0x110059ca; continue;
 }
 0x110059ca => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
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
pub fn f_110059eb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110059eb); }
 let mut pc: u32 = 0x110059eb;
 loop { match pc {
 0x110059eb => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110059ec(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110059ec); }
 let mut pc: u32 = 0x110059ec;
 loop { match pc {
 0x110059ec => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.fs_base)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.ecx, 0x30u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x11025758u32, v); }
  { let v: u32 = 0x11025828u32; cpu.w32(0x1102573cu32, v); }
  { let v: u32 = 0x11025818u32; cpu.w32(0x11025740u32, v); }
  { let v: u32 = 0x82727349u32; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x11025730u32; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005a28(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005a28); }
 let mut pc: u32 = 0x11005a28;
 loop { match pc {
 0x11005a28 => {
  { cpu.sub32(cpu.r32(0x1102ab2cu32), 0x0u32); }
  if !cpu.zf { pc = 0x11005a45; continue; }
  pc = 0x11005a31; continue;
 }
 0x11005a31 => {
  { let v: u32 = 0x1u32; cpu.w32(0x1102ab2cu32, v); }
  { let v = 0x1102ab14u32; cpu.push(v); }
  cpu.push(0x11005a45); f_1102412b(cpu);
  pc = 0x11005a45; continue;
 }
 0x11005a45 => {
  { let v = 0x1102ab14u32; cpu.push(v); }
  cpu.push(0x11005a4f); f_11024023(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005a50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005a50); }
 let mut pc: u32 = 0x11005a50;
 loop { match pc {
 0x11005a50 => {
  { let v = 0x1102ab14u32; cpu.push(v); }
  cpu.push(0x11005a5a); f_11024131(cpu);
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005a5c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005a5c); }
 let mut pc: u32 = 0x11005a5c;
 loop { match pc {
 0x11005a5c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005a68(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005a68); }
 let mut pc: u32 = 0x11005a68;
 loop { match pc {
 0x11005a68 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ebx)), 0xeeffaceu32); }
  if !cpu.zf { pc = 0x11005a90; continue; }
  pc = 0x11005a82; continue;
 }
 0x11005a82 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  cpu.push(0x11005a8b); f_11005b96(cpu);
  cpu.push(0x11005a90); f_11005793(cpu);
  pc = 0x11005a90; continue;
 }
 0x11005a90 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ebx)), 0xc00000fdu32); }
  if !cpu.zf { pc = 0x11005aac; continue; }
  pc = 0x11005a98; continue;
 }
 0x11005a98 => {
  { cpu.sub32(cpu.r32(0x110258a4u32), 0x0u32); }
  if cpu.zf { pc = 0x11005aac; continue; }
  pc = 0x11005aa1; continue;
 }
 0x11005aa1 => {
  { let v = 0x110258a8u32; cpu.push(v); }
  cpu.push(0x11005aab); f_11019d78(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11005aac; continue;
 }
 0x11005aac => {
  { cpu.sub32(cpu.r32(0x1102ab34u32), 0x0u32); }
  if cpu.zf { pc = 0x11005acd; continue; }
  pc = 0x11005ab5; continue;
 }
 0x11005ab5 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x1102ab34u32); cpu.push(0x11005ac2); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11005acd; continue; }
  pc = 0x11005ac9; continue;
 }
 0x11005ac9 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11005afd; continue;
 }
 0x11005acd => {
  { cpu.sub32(cpu.r32(0x1102ab30u32), 0x0u32); }
  if cpu.zf { pc = 0x11005aee; continue; }
  pc = 0x11005ad6; continue;
 }
 0x11005ad6 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0x1102ab30u32); cpu.push(0x11005ae3); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11005aee; continue; }
  pc = 0x11005aea; continue;
 }
 0x11005aea => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11005afd; continue;
 }
 0x11005aee => {
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11005afd); f_11024209(cpu);
  pc = 0x11005afd; continue;
 }
 0x11005afd => {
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
pub fn f_11005b04(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005b04); }
 let mut pc: u32 = 0x11005b04;
 loop { match pc {
 0x11005b04 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.xor32(cpu.edx, cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x11005a68u32; cpu.w32(0x4u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11005b1b); f_11005bb4(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005b20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005b20); }
 let mut pc: u32 = 0x11005b20;
 loop { match pc {
 0x11005b20 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11005b2c); f_11005bc9(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005b30(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005b30); }
 let mut pc: u32 = 0x11005b30;
 loop { match pc {
 0x11005b30 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x1102ab34u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x1102ab34u32, v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005b44(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005b44); }
 let mut pc: u32 = 0x11005b44;
 loop { match pc {
 0x11005b44 => {
  { let v: u32 = 0x11005a5cu32; cpu.w32(0x1102ab34u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005b50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005b50); }
 let mut pc: u32 = 0x11005b50;
 loop { match pc {
 0x11005b50 => {
  { let v: u32 = 0x11005a5cu32; cpu.w32(0x1102ab30u32, v); }
  { let v: u32 = 0x11005a5cu32; cpu.w32(0x1102ab34u32, v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005b68(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005b68); }
 let mut pc: u32 = 0x11005b68;
 loop { match pc {
 0x11005b68 => {
  { let v: u32 = cpu.r32(0x1102b52cu32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11005b78; continue; }
  pc = 0x11005b71; continue;
 }
 0x11005b71 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11005b77); f_11005b20(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11005b78; continue;
 }
 0x11005b78 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005b7c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005b7c); }
 let mut pc: u32 = 0x11005b7c;
 loop { match pc {
 0x11005b7c => {
  { let v: u32 = cpu.r32(0x1102b52cu32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11005b8c; continue; }
  pc = 0x11005b85; continue;
 }
 0x11005b85 => {
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11005b8b); f_11005b04(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11005b8c; continue;
 }
 0x11005b8c => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005b96(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005b96); }
 let mut pc: u32 = 0x11005b96;
 loop { match pc {
 0x11005b96 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x11005ba7u32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11005ba7); f_1102417f(cpu);
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005bab(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005bab); }
 let mut pc: u32 = 0x11005bab;
 loop { match pc {
 0x11005bab => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebp = v; }
  let t = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.push(0x11005bb0); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005bb4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005bb4); }
 let mut pc: u32 = 0x11005bb4;
 loop { match pc {
 0x11005bb4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005bc9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005bc9); }
 let mut pc: u32 = 0x11005bc9;
 loop { match pc {
 0x11005bc9 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.fs_base)); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, cpu.ecx); }
  if !cpu.zf { pc = 0x11005be2; continue; }
  pc = 0x11005bd9; continue;
 }
 0x11005bd9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.fs_base), v); }
  pc = 0x11005be0; continue;
 }
 0x11005be0 => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11005be2 => {
  { cpu.sub32(cpu.ecx, 0xffffffffu32); }
  if cpu.zf { cpu.poll(); pc = 0x11005be0; continue; }
  pc = 0x11005be7; continue;
 }
 0x11005be7 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.eax); }
  if cpu.zf { pc = 0x11005bef; continue; }
  pc = 0x11005beb; continue;
 }
 0x11005beb => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  cpu.poll(); pc = 0x11005be2; continue;
 }
 0x11005bef => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  cpu.poll(); pc = 0x11005be0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005bfc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005bfc); }
 let mut pc: u32 = 0x11005bfc;
 loop { match pc {
 0x11005bfc => {
  f_1100a4a0(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005c04(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005c04); }
 let mut pc: u32 = 0x11005c04;
 loop { match pc {
 0x11005c04 => {
  f_1100a608(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005c0c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005c0c); }
 let mut pc: u32 = 0x11005c0c;
 loop { match pc {
 0x11005c0c => {
  f_1100a4dc(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005c14(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005c14); }
 let mut pc: u32 = 0x11005c14;
 loop { match pc {
 0x11005c14 => {
  f_1100a528(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005c1c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005c1c); }
 let mut pc: u32 = 0x11005c1c;
 loop { match pc {
 0x11005c1c => {
  f_1100a53c(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005c24(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005c24); }
 let mut pc: u32 = 0x11005c24;
 loop { match pc {
 0x11005c24 => {
  f_11008970(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005c2c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005c2c); }
 let mut pc: u32 = 0x11005c2c;
 loop { match pc {
 0x11005c2c => {
  f_1100868c(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005c34(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005c34); }
 let mut pc: u32 = 0x11005c34;
 loop { match pc {
 0x11005c34 => {
  pc = 0x110086c8; continue;
 }
 0x110086c8 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x11025d6cu32); cpu.esi = v; }
  { let v: u32 = 0x110258bcu32; cpu.ebx = v; }
  pc = 0x110086f1; continue;
 }
 0x110086da => {
  { cpu.and8(cpu.r8(0x12u32.wrapping_add(cpu.ebx)), 0x3u8); }
  if cpu.zf { pc = 0x110086ee; continue; }
  pc = 0x110086e0; continue;
 }
 0x110086e0 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if cpu.zf { pc = 0x110086ee; continue; }
  pc = 0x110086e6; continue;
 }
 0x110086e6 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110086ec); f_11005ef8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x110086ee; continue;
 }
 0x110086ee => {
  { let v: u32 = cpu.ebx.wrapping_add(0x18u32); cpu.ebx = v; }
  pc = 0x110086f1; continue;
 }
 0x110086f1 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.esi.wrapping_add(0xffffffffu32); cpu.esi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x110086da; continue; }
  pc = 0x110086fa; continue;
 }
 0x110086fa => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005c3c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005c3c); }
 let mut pc: u32 = 0x11005c3c;
 loop { match pc {
 0x11005c3c => {
  f_110078ac(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005c44(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005c44); }
 let mut pc: u32 = 0x11005c44;
 loop { match pc {
 0x11005c44 => {
  f_1100a608(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005c4c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005c4c); }
 let mut pc: u32 = 0x11005c4c;
 loop { match pc {
 0x11005c4c => {
  f_1100a72c(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005c54(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005c54); }
 let mut pc: u32 = 0x11005c54;
 loop { match pc {
 0x11005c54 => {
  f_1100a774(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005c5c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005c5c); }
 let mut pc: u32 = 0x11005c5c;
 loop { match pc {
 0x11005c5c => {
  f_1100a7ec(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005c64(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005c64); }
 let mut pc: u32 = 0x11005c64;
 loop { match pc {
 0x11005c64 => {
  f_11008a64(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005c6c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005c6c); }
 let mut pc: u32 = 0x11005c6c;
 loop { match pc {
 0x11005c6c => {
  f_1100a9e4(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005c74(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005c74); }
 let mut pc: u32 = 0x11005c74;
 loop { match pc {
 0x11005c74 => {
  pc = 0x11008958; continue;
 }
 0x11008958 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x110263e0u32); cpu.eax = v; }
  { let v: u32 = !cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = !cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x110263e0u32, v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005c7c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005c7c); }
 let mut pc: u32 = 0x11005c7c;
 loop { match pc {
 0x11005c7c => {
  f_1100a9e4(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005c84(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005c84); }
 let mut pc: u32 = 0x11005c84;
 loop { match pc {
 0x11005c84 => {
  f_11008c4c(cpu); return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005c8c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005c8c); }
 let mut pc: u32 = 0x11005c8c;
 loop { match pc {
 0x11005c8c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.and8(cpu.r8(0x12u32.wrapping_add(cpu.ebx)), 0x4u8); }
  if cpu.zf { pc = 0x11005cab; continue; }
  pc = 0x11005ca1; continue;
 }
 0x11005ca1 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11005caa); f_110180b4(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11005cab; continue;
 }
 0x11005cab => {
  { let v: u16 = cpu.r16(0x12u32.wrapping_add(cpu.ebx)) & 0xfff3u16; cpu.w16(0x12u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0x17u32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), 0x2u32); }
  if cpu.zf { pc = 0x11005d02; continue; }
  pc = 0x11005cc4; continue;
 }
 0x11005cc4 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.cf || cpu.zf) { pc = 0x11005d02; continue; }
  pc = 0x11005cc8; continue;
 }
 0x11005cc8 => {
  { let v: u32 = 0x11008600u32; cpu.w32(0x110283ecu32, v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x11005cef; continue; }
  pc = 0x11005cd6; continue;
 }
 0x11005cd6 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x11005cdc); f_110181bc(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11005cea; continue; }
  pc = 0x11005ce3; continue;
 }
 0x11005ce3 => {
  { let v: u16 = cpu.r16(0x12u32.wrapping_add(cpu.ebx)) | 0x4u16; cpu.w16(0x12u32.wrapping_add(cpu.ebx), v); }
  pc = 0x11005cef; continue;
 }
 0x11005cea => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x11005d04; continue;
 }
 0x11005cef => {
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), 0x1u32); }
  if !cpu.zf { pc = 0x11005d02; continue; }
  pc = 0x11005cfd; continue;
 }
 0x11005cfd => {
  { let v: u16 = cpu.r16(0x12u32.wrapping_add(cpu.ebx)) | 0x8u16; cpu.w16(0x12u32.wrapping_add(cpu.ebx), v); }
  pc = 0x11005d02; continue;
 }
 0x11005d02 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11005d04; continue;
 }
 0x11005d04 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005d10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005d10); }
 let mut pc: u32 = 0x11005d10;
 loop { match pc {
 0x11005d10 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u16 = cpu.and16(cpu.r16(0x12u32.wrapping_add(cpu.eax)), 0xffcfu16); cpu.w16(0x12u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005d20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005d20); }
 let mut pc: u32 = 0x11005d20;
 loop { match pc {
 0x11005d20 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x3u32; cpu.edi = v; }
  { let v: u32 = 0x11025904u32; cpu.ebx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x11005d4e; continue;
 }
 0x11005d31 => {
  { cpu.sub8(cpu.r8(0x16u32.wrapping_add(cpu.ebx)), 0x0u8); }
  if (cpu.sf != cpu.of) { pc = 0x11005d4a; continue; }
  pc = 0x11005d37; continue;
 }
 0x11005d37 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11005d3d); f_11005e64(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11005d49; continue; }
  pc = 0x11005d42; continue;
 }
 0x11005d42 => {
  { let v: u32 = 0xffffd8f1u32; cpu.esi = v; }
  pc = 0x11005d4a; continue;
 }
 0x11005d49 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x11005d4a; continue;
 }
 0x11005d4a => {
  { let v: u32 = cpu.ebx.wrapping_add(0x18u32); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x11005d4e; continue;
 }
 0x11005d4e => {
  { cpu.sub32(cpu.edi, cpu.r32(0x11025d6cu32)); }
  if cpu.cf { cpu.poll(); pc = 0x11005d31; continue; }
  pc = 0x11005d56; continue;
 }
 0x11005d56 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if (cpu.sf == cpu.of) { pc = 0x11005d5f; continue; }
  pc = 0x11005d5a; continue;
 }
 0x11005d5a => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x11005d61; continue;
 }
 0x11005d5f => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x11005d61; continue;
 }
 0x11005d61 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005d68(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005d68); }
 let mut pc: u32 = 0x11005d68;
 loop { match pc {
 0x11005d68 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x302u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11005d7d); f_1100a7ec(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005d84(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005d84); }
 let mut pc: u32 = 0x11005d84;
 loop { match pc {
 0x11005d84 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11005d95); f_11002f40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0x8u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11005d9c; continue;
 }
 0x11005d9c => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11005da5); f_11023c98(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = 0xfffffffdu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  pc = 0x11005dae; continue;
 }
 0x11005dae => {
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 4u32); cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8) & 0xfu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0xau8); }
  if (cpu.sf == cpu.of) { pc = 0x11005dbf; continue; }
  pc = 0x11005dba; continue;
 }
 0x11005dba => {
  { let v: u32 = 0x30u32.wrapping_add(cpu.eax); cpu.ebx = v; }
  pc = 0x11005dc2; continue;
 }
 0x11005dbf => {
  { let v: u32 = 0x57u32.wrapping_add(cpu.eax); cpu.ebx = v; }
  pc = 0x11005dc2; continue;
 }
 0x11005dc2 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8) & 0xfu8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), 0xau8); }
  if (cpu.sf == cpu.of) { pc = 0x11005dd2; continue; }
  pc = 0x11005dcd; continue;
 }
 0x11005dcd => {
  { let v: u32 = 0x30u32.wrapping_add(cpu.eax); cpu.ebx = v; }
  pc = 0x11005dd5; continue;
 }
 0x11005dd2 => {
  { let v: u32 = 0x57u32.wrapping_add(cpu.eax); cpu.ebx = v; }
  pc = 0x11005dd5; continue;
 }
 0x11005dd5 => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, 0x4u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x11005dae; continue; }
  pc = 0x11005ddf; continue;
 }
 0x11005ddf => {
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11005def); f_11005e24(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x11005e05; continue; }
  pc = 0x11005df7; continue;
 }
 0x11005df7 => {
  { cpu.sub32(cpu.r32(0x11028340u32), 0x23u32); }
  if cpu.zf { cpu.poll(); pc = 0x11005d9c; continue; }
  pc = 0x11005e00; continue;
 }
 0x11005e00 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x11005e1c; continue;
 }
 0x11005e05 => {
  { let v: u32 = cpu.r32(0x11025e3cu32); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0xc000u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x11025d70u32.wrapping_add(cpu.ebx.wrapping_mul(4)), v); }
  pc = 0x11005e1c; continue;
 }
 0x11005e1c => {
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
pub fn f_11005e24(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005e24); }
 let mut pc: u32 = 0x11005e24;
 loop { match pc {
 0x11005e24 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11005e39); f_11008f70(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11005e46; continue; }
  pc = 0x11005e40; continue;
 }
 0x11005e40 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11005e46 => {
  { let v: u32 = cpu.r32(0x11025e3cu32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0xc000u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x11025d70u32.wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005e64(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005e64); }
 let mut pc: u32 = 0x11005e64;
 loop { match pc {
 0x11005e64 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x11005e7a; continue; }
  pc = 0x11005e71; continue;
 }
 0x11005e71 => {
  { let v: u16 = cpu.r16(0x14u32.wrapping_add(cpu.ebx)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x11005e7f; continue; }
  pc = 0x11005e7a; continue;
 }
 0x11005e7a => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x11005ef1; continue;
 }
 0x11005e7f => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebx)), 0x0u32); }
  if cpu.zf { pc = 0x11005eab; continue; }
  pc = 0x11005e85; continue;
 }
 0x11005e85 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if (cpu.sf == cpu.of) { pc = 0x11005e9b; continue; }
  pc = 0x11005e8b; continue;
 }
 0x11005e8b => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11005e91); f_11005ef8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11005e9b; continue; }
  pc = 0x11005e96; continue;
 }
 0x11005e96 => {
  { let v: u32 = cpu.or32(cpu.esi, 0xffffffffu32); cpu.esi = v; }
  pc = 0x11005eef; continue;
 }
 0x11005e9b => {
  { cpu.and8(cpu.r8(0x12u32.wrapping_add(cpu.ebx)), 0x4u8); }
  if cpu.zf { pc = 0x11005eab; continue; }
  pc = 0x11005ea1; continue;
 }
 0x11005ea1 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11005eaa); f_110180b4(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x11005eab; continue;
 }
 0x11005eab => {
  { let v: u32 = cpu.r8(0x16u32.wrapping_add(cpu.ebx)) as i8 as i32 as u32; cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11005eb5); f_1100a4dc(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u16 = 0x0u16; cpu.w16(0x12u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = 0xffu8; cpu.w8(0x16u32.wrapping_add(cpu.ebx), v); }
  { let v: u16 = cpu.r16(0x10u32.wrapping_add(cpu.ebx)); cpu.edi = (cpu.edi & 0xffff0000) | v as u32; }
  { cpu.and16((cpu.edi as u16), (cpu.edi as u16)); }
  if cpu.zf { pc = 0x11005eef; continue; }
  pc = 0x11005ed5; continue;
 }
 0x11005ed5 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x11005edf); f_11006ca8(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11005ee8); f_1100a9e4(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u16 = 0x0u16; cpu.w16(0x10u32.wrapping_add(cpu.ebx), v); }
  pc = 0x11005eef; continue;
 }
 0x11005eef => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x11005ef1; continue;
 }
 0x11005ef1 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005ef8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005ef8); }
 let mut pc: u32 = 0x11005ef8;
 loop { match pc {
 0x11005ef8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x11005f0d; continue; }
  pc = 0x11005f04; continue;
 }
 0x11005f04 => {
  cpu.push(0x11005f09); f_11006118(cpu);
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11005f77; continue;
 }
 0x11005f0d => {
  { let v: u16 = cpu.r16(0x14u32.wrapping_add(cpu.ebx)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.edx as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x11005f1b; continue; }
  pc = 0x11005f16; continue;
 }
 0x11005f16 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x11005f77; continue;
 }
 0x11005f1b => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if (cpu.sf != cpu.of) { pc = 0x11005f43; continue; }
  pc = 0x11005f21; continue;
 }
 0x11005f21 => {
  { cpu.and8(cpu.r8(0x12u32.wrapping_add(cpu.ebx)), 0x8u8); }
  if !cpu.zf { pc = 0x11005f2e; continue; }
  pc = 0x11005f27; continue;
 }
 0x11005f27 => {
  { let v: u32 = 0x17u32.wrapping_add(cpu.ebx); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0x0u32.wrapping_add(cpu.ebx))); }
  if !cpu.zf { pc = 0x11005f3f; continue; }
  pc = 0x11005f2e; continue;
 }
 0x11005f2e => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0x17u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ebx))); }
  if !cpu.zf { pc = 0x11005f3f; continue; }
  pc = 0x11005f3a; continue;
 }
 0x11005f3a => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x11005f3f; continue;
 }
 0x11005f3f => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11005f77; continue;
 }
 0x11005f43 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0x8u32.wrapping_add(cpu.ebx))); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)).wrapping_sub(cpu.esi); cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r8(0x16u32.wrapping_add(cpu.ebx)) as i8 as i32 as u32; cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11005f5e); f_11008c4c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.zf { pc = 0x11005f75; continue; }
  pc = 0x11005f65; continue;
 }
 0x11005f65 => {
  { cpu.and8(cpu.r8(0x13u32.wrapping_add(cpu.ebx)), 0x2u8); }
  if !cpu.zf { pc = 0x11005f75; continue; }
  pc = 0x11005f6b; continue;
 }
 0x11005f6b => {
  { let v: u16 = cpu.r16(0x12u32.wrapping_add(cpu.ebx)) | 0x10u16; cpu.w16(0x12u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x11005f77; continue;
 }
 0x11005f75 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11005f77; continue;
 }
 0x11005f77 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005f7c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005f7c); }
 let mut pc: u32 = 0x11005f7c;
 loop { match pc {
 0x11005f7c => {
  { let v = 0x110258bcu32; cpu.push(v); }
  cpu.push(0x11005f86); f_11006a64(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005f88(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005f88); }
 let mut pc: u32 = 0x11005f88;
 loop { match pc {
 0x11005f88 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11005f94); f_11006740(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x11005fa2; continue; }
  pc = 0x11005f9d; continue;
 }
 0x11005f9d => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x11005fa4; continue;
 }
 0x11005fa2 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11005fa4; continue;
 }
 0x11005fa4 => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11005fa8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11005fa8); }
 let mut pc: u32 = 0x11005fa8;
 loop { match pc {
 0x11005fa8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebx)), 0x0u32); }
  if cpu.zf { pc = 0x11006079; continue; }
  pc = 0x11005fc1; continue;
 }
 0x11005fc1 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.sf != cpu.of) { pc = 0x110060ad; continue; }
  pc = 0x11005fce; continue;
 }
 0x11005fce => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1100603d; continue; }
  pc = 0x11005fd5; continue;
 }
 0x11005fd5 => {
  { cpu.sub32(cpu.eax, cpu.r32(0xcu32.wrapping_add(cpu.ebp))); }
  if !cpu.cf { pc = 0x11005fdf; continue; }
  pc = 0x11005fda; continue;
 }
 0x11005fda => {
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11005fe5; continue;
 }
 0x11005fdf => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11005fe5; continue;
 }
 0x11005fe5 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0xau32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11005ff3); f_11002b0c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11006006; continue; }
  pc = 0x11005ffd; continue;
 }
 0x11005ffd => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11006006; continue;
 }
 0x11006006 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11006013); f_11002b2c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)).wrapping_add(cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)).wrapping_sub(cpu.ecx); cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.esi.wrapping_add(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)).wrapping_sub(cpu.eax); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x11006036; continue; }
  pc = 0x11006030; continue;
 }
 0x11006030 => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x1100606d; continue; }
  pc = 0x11006036; continue;
 }
 0x11006036 => {
  { let v: u32 = 0xau32; cpu.edi = v; }
  pc = 0x110060ad; continue;
 }
 0x1100603d => {
  { let v: u32 = cpu.dec32(cpu.r32(0x8u32.wrapping_add(cpu.ebx))); cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  if cpu.sf { pc = 0x1100604b; continue; }
  pc = 0x11006042; continue;
 }
 0x11006042 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) as u32; cpu.edi = v; }
  pc = 0x11006054; continue;
 }
 0x1100604b => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11006051); f_11006a50(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x11006054; continue;
 }
 0x11006054 => {
  { cpu.sub32(cpu.edi, 0xffffffffu32); }
  if !cpu.zf { pc = 0x11006060; continue; }
  pc = 0x11006059; continue;
 }
 0x11006059 => {
  { let v: u16 = cpu.r16(0x12u32.wrapping_add(cpu.ebx)) | 0x20u16; cpu.w16(0x12u32.wrapping_add(cpu.ebx), v); }
  pc = 0x110060ad; continue;
 }
 0x11006060 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.edi, 0xau32); }
  if cpu.zf { pc = 0x110060ad; continue; }
  pc = 0x1100606d; continue;
 }
 0x1100606d => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.sf == cpu.of) { cpu.poll(); pc = 0x11005fce; continue; }
  pc = 0x11006077; continue;
 }
 0x11006077 => {
  pc = 0x110060ad; continue;
 }
 0x11006079 => {
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x11006082; continue;
 }
 0x1100607d => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x11006082; continue;
 }
 0x11006082 => {
  { cpu.sub32(cpu.edi, 0xau32); }
  if cpu.zf { pc = 0x110060ad; continue; }
  pc = 0x11006087; continue;
 }
 0x11006087 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xcu32.wrapping_add(cpu.ebp))); cpu.w32(0xcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x110060ad; continue; }
  pc = 0x11006091; continue;
 }
 0x11006091 => {
  { let v: u32 = cpu.dec32(cpu.r32(0x8u32.wrapping_add(cpu.ebx))); cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  if cpu.sf { pc = 0x1100609f; continue; }
  pc = 0x11006096; continue;
 }
 0x11006096 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)) as u32; cpu.edi = v; }
  pc = 0x110060a8; continue;
 }
 0x1100609f => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110060a5); f_11006a50(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x110060a8; continue;
 }
 0x110060a8 => {
  { cpu.sub32(cpu.edi, 0xffffffffu32); }
  if !cpu.zf { cpu.poll(); pc = 0x1100607d; continue; }
  pc = 0x110060ad; continue;
 }
 0x110060ad => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  if !cpu.zf { pc = 0x110060b9; continue; }
  pc = 0x110060b0; continue;
 }
 0x110060b0 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x8u32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { pc = 0x110060b9; continue; }
  pc = 0x110060b5; continue;
 }
 0x110060b5 => {
  { let v: u32 = cpu.xor32(cpu.esi, cpu.esi); cpu.esi = v; }
  pc = 0x110060c9; continue;
 }
 0x110060b9 => {
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { cpu.and8(cpu.r8(0x12u32.wrapping_add(cpu.ebx)), 0x10u8); }
  if cpu.zf { pc = 0x110060c6; continue; }
  pc = 0x110060c2; continue;
 }
 0x110060c2 => {
  { let v: u32 = cpu.xor32(cpu.esi, cpu.esi); cpu.esi = v; }
  pc = 0x110060c9; continue;
 }
 0x110060c6 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  pc = 0x110060c9; continue;
 }
 0x110060c9 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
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
pub fn f_110060d8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110060d8); }
 let mut pc: u32 = 0x110060d8;
 loop { match pc {
 0x110060d8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110060ec); f_110090b4(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110060f7; continue; }
  pc = 0x110060f3; continue;
 }
 0x110060f3 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x110060fa; continue;
 }
 0x110060f7 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x110060fa; continue;
 }
 0x110060fa => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110060fc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110060fc); }
 let mut pc: u32 = 0x110060fc;
 loop { match pc {
 0x110060fc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11006108); f_11009174(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11006111; continue; }
  pc = 0x1100610d; continue;
 }
 0x1100610d => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11006114; continue;
 }
 0x11006111 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x11006114; continue;
 }
 0x11006114 => {
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11006118(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11006118); }
 let mut pc: u32 = 0x11006118;
 loop { match pc {
 0x11006118 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.ebp ^ cpu.ebp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x11025d6cu32); cpu.edi = v; }
  { let v: u32 = 0x110258bcu32; cpu.ebx = v; }
  pc = 0x11006162; continue;
 }
 0x1100612b => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x1100615f; continue; }
  pc = 0x11006132; continue;
 }
 0x11006132 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)).wrapping_sub(cpu.esi); cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r8(0x16u32.wrapping_add(cpu.ebx)) as i8 as i32 as u32; cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x1100614c); f_11008c4c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.zf { pc = 0x1100615e; continue; }
  pc = 0x11006153; continue;
 }
 0x11006153 => {
  { cpu.and8(cpu.r8(0x13u32.wrapping_add(cpu.ebx)), 0x2u8); }
  if !cpu.zf { pc = 0x1100615e; continue; }
  pc = 0x11006159; continue;
 }
 0x11006159 => {
  { let v: u16 = cpu.r16(0x12u32.wrapping_add(cpu.ebx)) | 0x10u16; cpu.w16(0x12u32.wrapping_add(cpu.ebx), v); }
  pc = 0x1100615e; continue;
 }
 0x1100615e => {
  { let v: u32 = cpu.inc32(cpu.ebp); cpu.ebp = v; }
  pc = 0x1100615f; continue;
 }
 0x1100615f => {
  { let v: u32 = cpu.ebx.wrapping_add(0x18u32); cpu.ebx = v; }
  pc = 0x11006162; continue;
 }
 0x11006162 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_add(0xffffffffu32); cpu.edi = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { cpu.poll(); pc = 0x1100612b; continue; }
  pc = 0x1100616b; continue;
 }
 0x1100616b => {
  { let v: u32 = cpu.ebp; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11006178(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11006178); }
 let mut pc: u32 = 0x11006178;
 loop { match pc {
 0x11006178 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x11025e3cu32, v); }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11006188(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11006188); }
 let mut pc: u32 = 0x11006188;
 loop { match pc {
 0x11006188 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x110061a4); f_11006c28(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110061ac(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110061ac); }
 let mut pc: u32 = 0x110061ac;
 loop { match pc {
 0x110061ac => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub8((cpu.eax as u8), 0x72u8); }
  if !cpu.zf { pc = 0x110061c6; continue; }
  pc = 0x110061bd; continue;
 }
 0x110061bd => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  pc = 0x110061f4; continue;
 }
 0x110061c6 => {
  { cpu.sub8((cpu.eax as u8), 0x77u8); }
  if !cpu.zf { pc = 0x110061db; continue; }
  pc = 0x110061ca; continue;
 }
 0x110061ca => {
  { let v: u32 = 0x301u32; cpu.edx = v; }
  { let v: u32 = 0x80u32; cpu.esi = v; }
  { let v: u32 = 0x2u32; cpu.ecx = v; }
  pc = 0x110061f4; continue;
 }
 0x110061db => {
  { cpu.sub8((cpu.eax as u8), 0x61u8); }
  if !cpu.zf { pc = 0x110061f0; continue; }
  pc = 0x110061df; continue;
 }
 0x110061df => {
  { let v: u32 = 0x901u32; cpu.edx = v; }
  { let v: u32 = 0x80u32; cpu.esi = v; }
  { let v: u32 = 0x2u32; cpu.ecx = v; }
  pc = 0x110061f4; continue;
 }
 0x110061f0 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11006271; continue;
 }
 0x110061f4 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub8((cpu.eax as u8), 0x2bu8); }
  if cpu.zf { pc = 0x11006208; continue; }
  pc = 0x110061fb; continue;
 }
 0x110061fb => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edi)), 0x2bu8); }
  if !cpu.zf { pc = 0x1100621e; continue; }
  pc = 0x11006200; continue;
 }
 0x11006200 => {
  { cpu.sub8((cpu.eax as u8), 0x74u8); }
  if cpu.zf { pc = 0x11006208; continue; }
  pc = 0x11006204; continue;
 }
 0x11006204 => {
  { cpu.sub8((cpu.eax as u8), 0x62u8); }
  if !cpu.zf { pc = 0x1100621e; continue; }
  pc = 0x11006208; continue;
 }
 0x11006208 => {
  { cpu.sub8((cpu.eax as u8), 0x2bu8); }
  if !cpu.zf { pc = 0x1100620e; continue; }
  pc = 0x1100620c; continue;
 }
 0x1100620c => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x1100620e; continue;
 }
 0x1100620e => {
  { let v: u32 = cpu.edx & 0xfffffffeu32; cpu.edx = v; }
  { let v: u32 = 0x180u32; cpu.esi = v; }
  { let v: u32 = cpu.edx | 0x2u32; cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.ecx = v; }
  pc = 0x1100621e; continue;
 }
 0x1100621e => {
  { cpu.sub8((cpu.eax as u8), 0x74u8); }
  if !cpu.zf { pc = 0x1100622a; continue; }
  pc = 0x11006222; continue;
 }
 0x11006222 => {
  { let v: u32 = cpu.or32(cpu.edx, 0x4000u32); cpu.edx = v; }
  pc = 0x1100625b; continue;
 }
 0x1100622a => {
  { cpu.sub8((cpu.eax as u8), 0x62u8); }
  if !cpu.zf { pc = 0x11006239; continue; }
  pc = 0x1100622e; continue;
 }
 0x1100622e => {
  { let v: u32 = cpu.edx | 0x8000u32; cpu.edx = v; }
  { let v: u32 = cpu.or32(cpu.ecx, 0x40u32); cpu.ecx = v; }
  pc = 0x1100625b; continue;
 }
 0x11006239 => {
  { cpu.sub8((cpu.eax as u8), 0x2bu8); }
  if cpu.zf { pc = 0x11006245; continue; }
  pc = 0x1100623d; continue;
 }
 0x1100623d => {
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x11006245; continue; }
  pc = 0x11006241; continue;
 }
 0x11006241 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11006271; continue;
 }
 0x11006245 => {
  { let v: u32 = cpu.r32(0x11025e3cu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0xc000u32; cpu.eax = v; }
  { let v: u32 = cpu.edx | cpu.eax; cpu.edx = v; }
  { cpu.and8(((cpu.edx >> 8) as u8), 0x80u8); }
  if cpu.zf { pc = 0x1100625b; continue; }
  pc = 0x11006258; continue;
 }
 0x11006258 => {
  { let v: u32 = cpu.or32(cpu.ecx, 0x40u32); cpu.ecx = v; }
  pc = 0x1100625b; continue;
 }
 0x1100625b => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x110085d0u32; cpu.w32(0x110283f0u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x11006271; continue;
 }
 0x11006271 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11006278(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11006278); }
 let mut pc: u32 = 0x11006278;
 loop { match pc {
 0x11006278 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11006293); f_110061ac(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x12u32.wrapping_add(cpu.ebx), v); }
  { cpu.and16((cpu.eax as u16), (cpu.eax as u16)); }
  if cpu.zf { pc = 0x110062c3; continue; }
  pc = 0x1100629f; continue;
 }
 0x1100629f => {
  { cpu.sub8(cpu.r8(0x16u32.wrapping_add(cpu.ebx)), 0x0u8); }
  if (cpu.sf == cpu.of) { pc = 0x110062d1; continue; }
  pc = 0x110062a5; continue;
 }
 0x110062a5 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx | cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110062b9); f_1100a7ec(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x16u32.wrapping_add(cpu.ebx), v); }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if (cpu.sf == cpu.of) { pc = 0x110062d1; continue; }
  pc = 0x110062c3; continue;
 }
 0x110062c3 => {
  { let v: u8 = 0xffu8; cpu.w8(0x16u32.wrapping_add(cpu.ebx), v); }
  { let v: u16 = 0x0u16; cpu.w16(0x12u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11006319; continue;
 }
 0x110062d1 => {
  { let v: u32 = cpu.r8(0x16u32.wrapping_add(cpu.ebx)) as i8 as i32 as u32; cpu.edx = v; }
  { cpu.and8(cpu.r8(0x11025d71u32.wrapping_add(cpu.edx.wrapping_mul(4))), 0x20u8); }
  if cpu.zf { pc = 0x110062e5; continue; }
  pc = 0x110062df; continue;
 }
 0x110062df => {
  { let v: u16 = cpu.r16(0x12u32.wrapping_add(cpu.ebx)) | 0x200u16; cpu.w16(0x12u32.wrapping_add(cpu.ebx), v); }
  pc = 0x110062e5; continue;
 }
 0x110062e5 => {
  { let v = 0x200u32; cpu.push(v); }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  { cpu.and8(cpu.r8(0x13u32.wrapping_add(cpu.ebx)), 0x2u8); }
  if !cpu.zf { pc = 0x110062f6; continue; }
  pc = 0x110062f5; continue;
 }
 0x110062f5 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  pc = 0x110062f6; continue;
 }
 0x110062f6 => {
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110062ff); f_11007790(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11006311; continue; }
  pc = 0x11006306; continue;
 }
 0x11006306 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100630c); f_11005e64(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11006319; continue;
 }
 0x11006311 => {
  { let v: u16 = 0x0u16; cpu.w16(0x10u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x11006319; continue;
 }
 0x11006319 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11006320(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11006320); }
 let mut pc: u32 = 0x11006320;
 loop { match pc {
 0x11006320 => {
  { let v: u32 = 0x110258bcu32; cpu.eax = v; }
  pc = 0x11006343; continue;
 }
 0x11006327 => {
  { let v: u32 = cpu.r32(0x11025d6cu32); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 3u32); cpu.edx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x110258bcu32); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if cpu.cf { pc = 0x11006340; continue; }
  pc = 0x1100633d; continue;
 }
 0x1100633d => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11006340 => {
  { let v: u32 = cpu.eax.wrapping_add(0x18u32); cpu.eax = v; }
  pc = 0x11006343; continue;
 }
 0x11006343 => {
  { cpu.sub8(cpu.r8(0x16u32.wrapping_add(cpu.eax)), 0x0u8); }
  if (cpu.sf == cpu.of) { cpu.poll(); pc = 0x11006327; continue; }
  pc = 0x11006349; continue;
 }
 0x11006349 => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1100634c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100634c); }
 let mut pc: u32 = 0x1100634c;
 loop { match pc {
 0x1100634c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11006355); f_11006320(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11006370; continue; }
  pc = 0x1100635b; continue;
 }
 0x1100635b => {
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100636b); f_11006278(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  pc = 0x11006370; continue;
 }
 0x11006370 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11006378(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11006378); }
 let mut pc: u32 = 0x11006378;
 loop { match pc {
 0x11006378 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x110063b0u32; cpu.push(v); }
  cpu.push(0x11006391); f_11007f2c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11006398(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11006398); }
 let mut pc: u32 = 0x11006398;
 loop { match pc {
 0x11006398 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0x110258d4u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110063a9); f_11006b34(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110063b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110063b0); }
 let mut pc: u32 = 0x110063b0;
 loop { match pc {
 0x110063b0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { cpu.and8(cpu.r8(0x12u32.wrapping_add(cpu.ebx)), 0x8u8); }
  if cpu.zf { pc = 0x110063fc; continue; }
  pc = 0x110063c6; continue;
 }
 0x110063c6 => {
  { let v: u32 = cpu.esi; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x110063f0; continue; }
  pc = 0x110063cf; continue;
 }
 0x110063cf => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edi)) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110063d9); f_11006b34(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x110063e6; continue; }
  pc = 0x110063df; continue;
 }
 0x110063df => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1100647e; continue;
 }
 0x110063e6 => {
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { cpu.poll(); pc = 0x110063cf; continue; }
  pc = 0x110063f0; continue;
 }
 0x110063f0 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x1100647e; continue;
 }
 0x110063fc => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1100644a; continue; }
  pc = 0x11006403; continue;
 }
 0x11006403 => {
  { cpu.sub32(cpu.eax, cpu.esi); }
  if cpu.cf { pc = 0x1100644a; continue; }
  pc = 0x11006407; continue;
 }
 0x11006407 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.esi); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x1100642f; continue; }
  pc = 0x11006412; continue;
 }
 0x11006412 => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x11006420; continue; }
  pc = 0x11006416; continue;
 }
 0x11006416 => {
  { let v: u32 = cpu.edx | 0xffffffffu32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  pc = 0x1100642f; continue;
 }
 0x11006420 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11006426); f_11005ef8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1100642f; continue; }
  pc = 0x1100642b; continue;
 }
 0x1100642b => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1100647e; continue;
 }
 0x1100642f => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11006439); f_11002b2c(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.ebx)), cpu.esi); cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x1100647e; continue;
 }
 0x1100644a => {
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebx)), 0x0u32); }
  if cpu.zf { pc = 0x11006465; continue; }
  pc = 0x11006450; continue;
 }
 0x11006450 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if cpu.zf { pc = 0x11006465; continue; }
  pc = 0x11006456; continue;
 }
 0x11006456 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100645c); f_11005ef8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11006465; continue; }
  pc = 0x11006461; continue;
 }
 0x11006461 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1100647e; continue;
 }
 0x11006465 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r8(0x16u32.wrapping_add(cpu.ebx)) as i8 as i32 as u32; cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11006471); f_11008c4c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.cf || cpu.zf) { pc = 0x1100647c; continue; }
  pc = 0x11006478; continue;
 }
 0x11006478 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1100647e; continue;
 }
 0x1100647c => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x1100647e; continue;
 }
 0x1100647e => {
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
pub fn f_11006484(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11006484); }
 let mut pc: u32 = 0x11006484;
 loop { match pc {
 0x11006484 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x110064bc; continue; }
  pc = 0x11006490; continue;
 }
 0x11006490 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11006496); f_11002f40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110064bc; continue; }
  pc = 0x1100649d; continue;
 }
 0x1100649d => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110064a8); f_110063b0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110064b7; continue; }
  pc = 0x110064af; continue;
 }
 0x110064af => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebx).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x110064be; continue;
 }
 0x110064b7 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x110064be; continue;
 }
 0x110064bc => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x110064be; continue;
 }
 0x110064be => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110064c4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110064c4); }
 let mut pc: u32 = 0x110064c4;
 loop { match pc {
 0x110064c4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebx)), 0x0u32); }
  if cpu.zf { pc = 0x110065bf; continue; }
  pc = 0x110064e3; continue;
 }
 0x110064e3 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110065ea; continue; }
  pc = 0x110064eb; continue;
 }
 0x110064eb => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11006521; continue; }
  pc = 0x110064f2; continue;
 }
 0x110064f2 => {
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.cf { pc = 0x110064fa; continue; }
  pc = 0x110064f6; continue;
 }
 0x110064f6 => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x110064fc; continue;
 }
 0x110064fa => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  pc = 0x110064fc; continue;
 }
 0x110064fc => {
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11006509); f_11002b2c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)).wrapping_add(cpu.edi); cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)).wrapping_sub(cpu.edi); cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if !cpu.zf { pc = 0x1100651c; continue; }
  pc = 0x11006515; continue;
 }
 0x11006515 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x110065ec; continue;
 }
 0x1100651c => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)).wrapping_add(cpu.edi); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.edi); cpu.esi = v; }
  pc = 0x11006521; continue;
 }
 0x11006521 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { cpu.sub32(cpu.esi, cpu.ecx); }
  if cpu.cf { pc = 0x11006587; continue; }
  pc = 0x11006528; continue;
 }
 0x11006528 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v = cpu.ecx; cpu.div32(v); }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.edx); cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r8(0x16u32.wrapping_add(cpu.ebx)) as i8 as i32 as u32; cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11006541); f_11008a64(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if !cpu.zf { pc = 0x11006552; continue; }
  pc = 0x1100654b; continue;
 }
 0x1100654b => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x110065ec; continue;
 }
 0x11006552 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x11006562; continue; }
  pc = 0x11006558; continue;
 }
 0x11006558 => {
  { let v: u16 = cpu.or16(cpu.r16(0x12u32.wrapping_add(cpu.ebx)), 0x10u16); cpu.w16(0x12u32.wrapping_add(cpu.ebx), v); }
  pc = 0x110065ea; continue;
 }
 0x11006562 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)).wrapping_add(cpu.edx); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp))); }
  if cpu.zf { pc = 0x11006587; continue; }
  pc = 0x11006570; continue;
 }
 0x11006570 => {
  { cpu.and8(cpu.r8(0x12u32.wrapping_add(cpu.ebx)), 0x40u8); }
  if !cpu.zf { pc = 0x11006580; continue; }
  pc = 0x11006576; continue;
 }
 0x11006576 => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { cpu.poll(); pc = 0x110064e3; continue; }
  pc = 0x11006580; continue;
 }
 0x11006580 => {
  { let v: u16 = cpu.or16(cpu.r16(0x12u32.wrapping_add(cpu.ebx)), 0x20u16); cpu.w16(0x12u32.wrapping_add(cpu.ebx), v); }
  pc = 0x110065ea; continue;
 }
 0x11006587 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100658d); f_11006a64(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110065a2; continue; }
  pc = 0x11006594; continue;
 }
 0x11006594 => {
  { let v: u8 = cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  pc = 0x110065a9; continue;
 }
 0x110065a2 => {
  { let v: u16 = cpu.or16(cpu.r16(0x12u32.wrapping_add(cpu.ebx)), 0x20u16); cpu.w16(0x12u32.wrapping_add(cpu.ebx), v); }
  pc = 0x110065ea; continue;
 }
 0x110065a9 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { cpu.poll(); pc = 0x110064eb; continue; }
  pc = 0x110065b1; continue;
 }
 0x110065b1 => {
  pc = 0x110065ea; continue;
 }
 0x110065b3 => {
  { let v: u8 = cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.dec32(cpu.esi); cpu.esi = v; }
  pc = 0x110065bf; continue;
 }
 0x110065bf => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110065df; continue; }
  pc = 0x110065c3; continue;
 }
 0x110065c3 => {
  { let v: u32 = cpu.dec32(cpu.r32(0x8u32.wrapping_add(cpu.ebx))); cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  if cpu.sf { pc = 0x110065d2; continue; }
  pc = 0x110065c8; continue;
 }
 0x110065c8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x110065d9; continue;
 }
 0x110065d2 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110065d8); f_11006a50(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x110065d9; continue;
 }
 0x110065d9 => {
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { cpu.poll(); pc = 0x110065b3; continue; }
  pc = 0x110065df; continue;
 }
 0x110065df => {
  { cpu.sub32(cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)), 0xffffffffu32); }
  if !cpu.zf { pc = 0x110065ea; continue; }
  pc = 0x110065e5; continue;
 }
 0x110065e5 => {
  { let v: u16 = cpu.or16(cpu.r16(0x12u32.wrapping_add(cpu.ebx)), 0x20u16); cpu.w16(0x12u32.wrapping_add(cpu.ebx), v); }
  pc = 0x110065ea; continue;
 }
 0x110065ea => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x110065ec; continue;
 }
 0x110065ec => {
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
pub fn f_110065f4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110065f4); }
 let mut pc: u32 = 0x110065f4;
 loop { match pc {
 0x110065f4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x11006604; continue; }
  pc = 0x11006600; continue;
 }
 0x11006600 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11006623; continue;
 }
 0x11006604 => {
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.imul2_32(cpu.ebx, cpu.r32(0x10u32.wrapping_add(cpu.ebp))); cpu.ebx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11006618); f_110064c4(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx.wrapping_sub(cpu.eax); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v = cpu.esi; cpu.div32(v); }
  pc = 0x11006623; continue;
 }
 0x11006623 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11006628(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11006628); }
 let mut pc: u32 = 0x11006628;
 loop { match pc {
 0x11006628 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u16 = cpu.r16(0x14u32.wrapping_add(cpu.ebx)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if cpu.zf { pc = 0x1100663d; continue; }
  pc = 0x11006638; continue;
 }
 0x11006638 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1100663d => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11006643); f_11005e64(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11006654); f_11006278(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1100665c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100665c); }
 let mut pc: u32 = 0x1100665c;
 loop { match pc {
 0x1100665c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x11007e20u32; cpu.push(v); }
  { let v = 0x11006a64u32; cpu.push(v); }
  cpu.push(0x1100667a); f_11006f94(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11006680(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11006680); }
 let mut pc: u32 = 0x11006680;
 loop { match pc {
 0x11006680 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if (cpu.sf == cpu.of) { pc = 0x11006698; continue; }
  pc = 0x1100668e; continue;
 }
 0x1100668e => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  pc = 0x1100669c; continue;
 }
 0x11006698 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  pc = 0x1100669c; continue;
 }
 0x1100669c => {
  { cpu.and8(cpu.r8(0x12u32.wrapping_add(cpu.ebx)), 0x40u8); }
  if cpu.zf { pc = 0x110066a7; continue; }
  pc = 0x110066a2; continue;
 }
 0x110066a2 => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110066a7 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), 0x0u32); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  if (cpu.sf == cpu.of) { pc = 0x110066cc; continue; }
  pc = 0x110066af; continue;
 }
 0x110066af => {
  pc = 0x110066b8; continue;
 }
 0x110066b1 => {
  { let v: u32 = cpu.dec32(cpu.edx); cpu.edx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edx)), 0xau8); }
  if !cpu.zf { pc = 0x110066b8; continue; }
  pc = 0x110066b7; continue;
 }
 0x110066b7 => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  pc = 0x110066b8; continue;
 }
 0x110066b8 => {
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xffffffffu32); cpu.eax = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { cpu.poll(); pc = 0x110066b1; continue; }
  pc = 0x110066c1; continue;
 }
 0x110066c1 => {
  pc = 0x110066d5; continue;
 }
 0x110066c3 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.sub8((cpu.ebx as u8), 0xau8); }
  if !cpu.zf { pc = 0x110066cc; continue; }
  pc = 0x110066cb; continue;
 }
 0x110066cb => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  pc = 0x110066cc; continue;
 }
 0x110066cc => {
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xffffffffu32); cpu.eax = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { cpu.poll(); pc = 0x110066c3; continue; }
  pc = 0x110066d5; continue;
 }
 0x110066d5 => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110066dc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110066dc); }
 let mut pc: u32 = 0x110066dc;
 loop { match pc {
 0x110066dc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110066f1); f_11005ef8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x110066fb; continue; }
  pc = 0x110066f6; continue;
 }
 0x110066f6 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x11006738; continue;
 }
 0x110066fb => {
  { cpu.sub32(cpu.esi, 0x1u32); }
  if !cpu.zf { pc = 0x1100670f; continue; }
  pc = 0x11006700; continue;
 }
 0x11006700 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1100670f; continue; }
  pc = 0x11006706; continue;
 }
 0x11006706 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100670c); f_11006680(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  pc = 0x1100670f; continue;
 }
 0x1100670f => {
  { let v: u16 = cpu.r16(0x12u32.wrapping_add(cpu.ebx)) & 0xfe5fu16; cpu.w16(0x12u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r8(0x16u32.wrapping_add(cpu.ebx)) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1100672b); f_1100a774(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x11006736; continue; }
  pc = 0x11006731; continue;
 }
 0x11006731 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x11006738; continue;
 }
 0x11006736 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11006738; continue;
 }
 0x11006738 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11006740(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11006740); }
 let mut pc: u32 = 0x11006740;
 loop { match pc {
 0x11006740 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r8(0x16u32.wrapping_add(cpu.ebx)) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11006757); f_1100a774(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110067b7; continue; }
  pc = 0x1100675f; continue;
 }
 0x1100675f => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if (cpu.sf == cpu.of) { pc = 0x110067ae; continue; }
  pc = 0x11006765; continue;
 }
 0x11006765 => {
  { let v: u32 = cpu.r8(0x16u32.wrapping_add(cpu.ebx)) as i8 as i32 as u32; cpu.edx = v; }
  { cpu.and8(cpu.r8(0x11025d71u32.wrapping_add(cpu.edx.wrapping_mul(4))), 0x8u8); }
  if cpu.zf { pc = 0x110067a3; continue; }
  pc = 0x11006773; continue;
 }
 0x11006773 => {
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v = 0x2u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r8(0x16u32.wrapping_add(cpu.ebx)) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11006783); f_1100a774(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x110067b7; continue; }
  pc = 0x1100678b; continue;
 }
 0x1100678b => {
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r8(0x16u32.wrapping_add(cpu.ebx)) as i8 as i32 as u32; cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11006798); f_1100a774(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x110067a3; continue; }
  pc = 0x1100679e; continue;
 }
 0x1100679e => {
  { let v: u32 = cpu.or32(cpu.esi, 0xffffffffu32); cpu.esi = v; }
  pc = 0x110067b7; continue;
 }
 0x110067a3 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110067a9); f_11006680(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esi, cpu.eax); cpu.esi = v; }
  pc = 0x110067b7; continue;
 }
 0x110067ae => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110067b4); f_11006680(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.sub32(cpu.esi, cpu.eax); cpu.esi = v; }
  pc = 0x110067b7; continue;
 }
 0x110067b7 => {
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
pub fn f_110067c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110067c0); }
 let mut pc: u32 = 0x110067c0;
 loop { match pc {
 0x110067c0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110067d4); f_110066dc(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110067dc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110067dc); }
 let mut pc: u32 = 0x110067dc;
 loop { match pc {
 0x110067dc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x110067ef; continue; }
  pc = 0x110067eb; continue;
 }
 0x110067eb => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x11006809; continue;
 }
 0x110067ef => {
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.imul2_32(cpu.ecx, cpu.esi); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11006802); f_110063b0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v = cpu.ebx; cpu.div32(v); }
  pc = 0x11006809; continue;
 }
 0x11006809 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11006810(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11006810); }
 let mut pc: u32 = 0x11006810;
 loop { match pc {
 0x11006810 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  cpu.push(0x11006822); f_11009738(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11006828(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11006828); }
 let mut pc: u32 = 0x11006828;
 loop { match pc {
 0x11006828 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x1100683f); f_11009398(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x1100684b; continue; }
  pc = 0x11006846; continue;
 }
 0x11006846 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1100685f; continue;
 }
 0x1100684b => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u16 = cpu.r16(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u16 = cpu.r16(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0x2u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1100685f; continue;
 }
 0x1100685f => {
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11006864(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11006864); }
 let mut pc: u32 = 0x11006864;
 loop { match pc {
 0x11006864 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = 0x110258bcu32; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  pc = 0x11006879; continue;
 }
 0x11006874 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x11006879; continue;
 }
 0x11006879 => {
  { let v: u32 = cpu.dec32(cpu.r32(0x8u32.wrapping_add(cpu.edi))); cpu.w32(0x8u32.wrapping_add(cpu.edi), v); }
  if cpu.sf { pc = 0x11006887; continue; }
  pc = 0x1100687e; continue;
 }
 0x1100687e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.edi))); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edx)) as u32; cpu.esi = v; }
  pc = 0x11006890; continue;
 }
 0x11006887 => {
  { let v = cpu.edi; cpu.push(v); }
  cpu.push(0x1100688d); f_11006a50(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x11006890; continue;
 }
 0x11006890 => {
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if cpu.zf { pc = 0x1100689a; continue; }
  pc = 0x11006895; continue;
 }
 0x11006895 => {
  { cpu.sub32(cpu.esi, 0xau32); }
  if !cpu.zf { cpu.poll(); pc = 0x11006874; continue; }
  pc = 0x1100689a; continue;
 }
 0x1100689a => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  if !cpu.zf { pc = 0x110068a6; continue; }
  pc = 0x1100689d; continue;
 }
 0x1100689d => {
  { cpu.sub32(cpu.ebx, cpu.r32(0x8u32.wrapping_add(cpu.ebp))); }
  if !cpu.zf { pc = 0x110068a6; continue; }
  pc = 0x110068a2; continue;
 }
 0x110068a2 => {
  { let v: u32 = cpu.xor32(cpu.ebx, cpu.ebx); cpu.ebx = v; }
  pc = 0x110068b6; continue;
 }
 0x110068a6 => {
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { cpu.and8(cpu.r8(0x12u32.wrapping_add(cpu.edi)), 0x10u8); }
  if cpu.zf { pc = 0x110068b3; continue; }
  pc = 0x110068af; continue;
 }
 0x110068af => {
  { let v: u32 = cpu.xor32(cpu.ebx, cpu.ebx); cpu.ebx = v; }
  pc = 0x110068b6; continue;
 }
 0x110068b3 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  pc = 0x110068b6; continue;
 }
 0x110068b6 => {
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
pub fn f_110068c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110068c0); }
 let mut pc: u32 = 0x110068c0;
 loop { match pc {
 0x110068c0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.esi = v; }
  pc = 0x110068d1; continue;
 }
 0x110068d1 => {
  { let v: u32 = cpu.dec32(cpu.r32(0x8u32.wrapping_add(cpu.ebx))); cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  if cpu.sf { pc = 0x110068e0; continue; }
  pc = 0x110068d6; continue;
 }
 0x110068d6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  pc = 0x110068e9; continue;
 }
 0x110068e0 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110068e6); f_11006a50(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  pc = 0x110068e9; continue;
 }
 0x110068e9 => {
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  if !cpu.zf { pc = 0x110068f4; continue; }
  pc = 0x110068ef; continue;
 }
 0x110068ef => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x11006903; continue;
 }
 0x110068f4 => {
  { let v: u8 = cpu.r8(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub32(cpu.edi, 0x4u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x110068d1; continue; }
  pc = 0x11006900; continue;
 }
 0x11006900 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x11006903; continue;
 }
 0x11006903 => {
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
pub fn f_1100690c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100690c); }
 let mut pc: u32 = 0x1100690c;
 loop { match pc {
 0x1100690c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11006918); f_11006a64(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1100691c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100691c); }
 let mut pc: u32 = 0x1100691c;
 loop { match pc {
 0x1100691c => {
  { let v: u32 = cpu.dec32(cpu.r32(0x110258c4u32)); cpu.w32(0x110258c4u32, v); }
  if cpu.sf { pc = 0x11006934; continue; }
  pc = 0x11006924; continue;
 }
 0x11006924 => {
  { let v: u32 = cpu.r32(0x110258bcu32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x110258bcu32)); cpu.w32(0x110258bcu32, v); }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.eax)) as u32; cpu.eax = v; }
  pc = 0x1100693f; continue;
 }
 0x11006934 => {
  { let v = 0x110258bcu32; cpu.push(v); }
  cpu.push(0x1100693e); f_11006a50(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x1100693f; continue;
 }
 0x1100693f => {
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11006940(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11006940); }
 let mut pc: u32 = 0x11006940;
 loop { match pc {
 0x11006940 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11006950); f_11006b34(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11006958(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11006958); }
 let mut pc: u32 = 0x11006958;
 loop { match pc {
 0x11006958 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x110258dcu32)); cpu.w32(0x110258dcu32, v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  if !cpu.sf { pc = 0x1100697a; continue; }
  pc = 0x11006967; continue;
 }
 0x11006967 => {
  { let v: u32 = cpu.r32(0x110258d4u32); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x110258d4u32)); cpu.w32(0x110258d4u32, v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x11006988; continue;
 }
 0x1100697a => {
  { let v = 0x110258d4u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11006985); f_11008700(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x11006988; continue;
 }
 0x11006988 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1100698c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100698c); }
 let mut pc: u32 = 0x1100698c;
 loop { match pc {
 0x1100698c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u16 = cpu.r16(0x12u32.wrapping_add(cpu.eax)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.and32(cpu.eax, 0x20u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1100699c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100699c); }
 let mut pc: u32 = 0x1100699c;
 loop { match pc {
 0x1100699c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u16 = cpu.r16(0x12u32.wrapping_add(cpu.eax)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u32 = cpu.and32(cpu.eax, 0x10u32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110069ac(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110069ac); }
 let mut pc: u32 = 0x110069ac;
 loop { match pc {
 0x110069ac => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r8(0x16u32.wrapping_add(cpu.eax)) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110069b8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110069b8); }
 let mut pc: u32 = 0x110069b8;
 loop { match pc {
 0x110069b8 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = 0x32u32; cpu.esi = v; }
  { let v: u32 = 0x110258bcu32; cpu.ebx = v; }
  pc = 0x110069e0; continue;
 }
 0x110069c6 => {
  { let v: u32 = cpu.r16(0x12u32.wrapping_add(cpu.ebx)) as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x300u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x300u32); }
  if !cpu.zf { pc = 0x110069dd; continue; }
  pc = 0x110069d6; continue;
 }
 0x110069d6 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110069dc); f_11005ef8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  pc = 0x110069dd; continue;
 }
 0x110069dd => {
  { let v: u32 = cpu.ebx.wrapping_add(0x18u32); cpu.ebx = v; }
  pc = 0x110069e0; continue;
 }
 0x110069e0 => {
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.esi.wrapping_add(0xffffffffu32); cpu.esi = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { cpu.poll(); pc = 0x110069c6; continue; }
  pc = 0x110069e9; continue;
 }
 0x110069e9 => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110069ec(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110069ec); }
 let mut pc: u32 = 0x110069ec;
 loop { match pc {
 0x110069ec => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.and8(cpu.r8(0x13u32.wrapping_add(cpu.ebx)), 0x2u8); }
  if cpu.zf { pc = 0x110069fe; continue; }
  pc = 0x110069f9; continue;
 }
 0x110069f9 => {
  cpu.push(0x110069fe); f_110069b8(cpu);
  pc = 0x110069fe; continue;
 }
 0x110069fe => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r8(0x16u32.wrapping_add(cpu.ebx)) as i8 as i32 as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11006a12); f_11008a64(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11006a27; continue; }
  pc = 0x11006a1c; continue;
 }
 0x11006a1c => {
  { let v: u16 = cpu.r16(0x12u32.wrapping_add(cpu.ebx)) & 0xffdfu16; cpu.w16(0x12u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11006a27 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if !cpu.zf { pc = 0x11006a40; continue; }
  pc = 0x11006a2d; continue;
 }
 0x11006a2d => {
  { let v: u16 = cpu.r16(0x12u32.wrapping_add(cpu.ebx)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.edx as u16) & 0xfe7fu16; cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.edx as u16) | 0x20u16; cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.edx as u16); cpu.w16(0x12u32.wrapping_add(cpu.ebx), v); }
  pc = 0x11006a4a; continue;
 }
 0x11006a40 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u16 = cpu.r16(0x12u32.wrapping_add(cpu.ebx)) | 0x10u16; cpu.w16(0x12u32.wrapping_add(cpu.ebx), v); }
  pc = 0x11006a4a; continue;
 }
 0x11006a4a => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11006a50(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11006a50); }
 let mut pc: u32 = 0x11006a50;
 loop { match pc {
 0x11006a50 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.eax))); cpu.w32(0x8u32.wrapping_add(cpu.eax), v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11006a5f); f_11006a64(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11006a64(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11006a64); }
 let mut pc: u32 = 0x11006a64;
 loop { match pc {
 0x11006a64 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x11006a75; continue; }
  pc = 0x11006a6f; continue;
 }
 0x11006a6f => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11006a75 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11006a89; continue; }
  pc = 0x11006a7b; continue;
 }
 0x11006a7b => {
  { let v: u32 = cpu.dec32(cpu.r32(0x8u32.wrapping_add(cpu.ebx))); cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11006a89 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if (cpu.sf != cpu.of) { pc = 0x11006a9d; continue; }
  pc = 0x11006a8f; continue;
 }
 0x11006a8f => {
  { cpu.and16(cpu.r16(0x12u32.wrapping_add(cpu.ebx)), 0x110u16); }
  if !cpu.zf { pc = 0x11006a9d; continue; }
  pc = 0x11006a97; continue;
 }
 0x11006a97 => {
  { cpu.and8(cpu.r8(0x12u32.wrapping_add(cpu.ebx)), 0x1u8); }
  if !cpu.zf { pc = 0x11006aa8; continue; }
  pc = 0x11006a9d; continue;
 }
 0x11006a9d => {
  { let v: u16 = cpu.r16(0x12u32.wrapping_add(cpu.ebx)) | 0x10u16; cpu.w16(0x12u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11006aa8 => {
  { let v: u16 = cpu.r16(0x12u32.wrapping_add(cpu.ebx)) | 0x80u16; cpu.w16(0x12u32.wrapping_add(cpu.ebx), v); }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebx)), 0x0u32); }
  if cpu.zf { pc = 0x11006ad3; continue; }
  pc = 0x11006ab4; continue;
 }
 0x11006ab4 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11006aba); f_110069ec(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11006ac5; continue; }
  pc = 0x11006abf; continue;
 }
 0x11006abf => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11006ac5 => {
  { let v: u32 = cpu.dec32(cpu.r32(0x8u32.wrapping_add(cpu.ebx))); cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11006ad3 => {
  { cpu.and8(cpu.r8(0x13u32.wrapping_add(cpu.ebx)), 0x2u8); }
  if cpu.zf { pc = 0x11006ade; continue; }
  pc = 0x11006ad9; continue;
 }
 0x11006ad9 => {
  cpu.push(0x11006ade); f_110069b8(cpu);
  pc = 0x11006ade; continue;
 }
 0x11006ade => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x1102acc8u32; cpu.push(v); }
  { let v: u32 = cpu.r8(0x16u32.wrapping_add(cpu.ebx)) as i8 as i32 as u32; cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11006aef); f_11008a64(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11006b21; continue; }
  pc = 0x11006af6; continue;
 }
 0x11006af6 => {
  { let v: u32 = cpu.r8(0x16u32.wrapping_add(cpu.ebx)) as i8 as i32 as u32; cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11006b00); f_11008970(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x11006b0b; continue; }
  pc = 0x11006b04; continue;
 }
 0x11006b04 => {
  { let v: u16 = cpu.r16(0x12u32.wrapping_add(cpu.ebx)) | 0x10u16; cpu.w16(0x12u32.wrapping_add(cpu.ebx), v); }
  pc = 0x11006b1b; continue;
 }
 0x11006b0b => {
  { let v: u16 = cpu.r16(0x12u32.wrapping_add(cpu.ebx)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16) & 0xfe7fu16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16) | 0x20u16; cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x12u32.wrapping_add(cpu.ebx), v); }
  pc = 0x11006b1b; continue;
 }
 0x11006b1b => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11006b21 => {
  { let v: u16 = cpu.r16(0x12u32.wrapping_add(cpu.ebx)) & 0xffdfu16; cpu.w16(0x12u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x1102acc8u32); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11006b34(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11006b34); }
 let mut pc: u32 = 0x11006b34;
 loop { match pc {
 0x11006b34 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u8 = cpu.r8(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), 0xffffffffu32); }
  if (cpu.sf == cpu.of) { pc = 0x11006b83; continue; }
  pc = 0x11006b48; continue;
 }
 0x11006b48 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.ebx))); cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { cpu.and8(cpu.r8(0x12u32.wrapping_add(cpu.ebx)), 0x8u8); }
  if cpu.zf { pc = 0x11006b79; continue; }
  pc = 0x11006b5a; continue;
 }
 0x11006b5a => {
  { cpu.sub8(cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)), 0xau8); }
  if cpu.zf { pc = 0x11006b66; continue; }
  pc = 0x11006b60; continue;
 }
 0x11006b60 => {
  { cpu.sub8(cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)), 0xdu8); }
  if !cpu.zf { pc = 0x11006b79; continue; }
  pc = 0x11006b66; continue;
 }
 0x11006b66 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11006b6c); f_11005ef8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11006b79; continue; }
  pc = 0x11006b71; continue;
 }
 0x11006b71 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x11006c23; continue;
 }
 0x11006b79 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x11006c23; continue;
 }
 0x11006b83 => {
  { let v: u16 = cpu.r16(0x12u32.wrapping_add(cpu.ebx)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.and8((cpu.eax as u8), 0x90u8); }
  if !cpu.zf { pc = 0x11006b8f; continue; }
  pc = 0x11006b8b; continue;
 }
 0x11006b8b => {
  { cpu.and8((cpu.eax as u8), 0x2u8); }
  if !cpu.zf { pc = 0x11006b9c; continue; }
  pc = 0x11006b8f; continue;
 }
 0x11006b8f => {
  { let v: u16 = cpu.r16(0x12u32.wrapping_add(cpu.ebx)) | 0x10u16; cpu.w16(0x12u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x11006c23; continue;
 }
 0x11006b9c => {
  { let v: u16 = cpu.r16(0x12u32.wrapping_add(cpu.ebx)) | 0x100u16; cpu.w16(0x12u32.wrapping_add(cpu.ebx), v); }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebx)), 0x0u32); }
  if cpu.zf { pc = 0x11006bf8; continue; }
  pc = 0x11006ba8; continue;
 }
 0x11006ba8 => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if cpu.zf { pc = 0x11006bbe; continue; }
  pc = 0x11006bae; continue;
 }
 0x11006bae => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11006bb4); f_11005ef8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11006bbe; continue; }
  pc = 0x11006bb9; continue;
 }
 0x11006bb9 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x11006c23; continue;
 }
 0x11006bbe => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.neg32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.ebx))); cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { cpu.and8(cpu.r8(0x12u32.wrapping_add(cpu.ebx)), 0x8u8); }
  if cpu.zf { pc = 0x11006bf1; continue; }
  pc = 0x11006bd5; continue;
 }
 0x11006bd5 => {
  { cpu.sub8(cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)), 0xau8); }
  if cpu.zf { pc = 0x11006be1; continue; }
  pc = 0x11006bdb; continue;
 }
 0x11006bdb => {
  { cpu.sub8(cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)), 0xdu8); }
  if !cpu.zf { pc = 0x11006bf1; continue; }
  pc = 0x11006be1; continue;
 }
 0x11006be1 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11006be7); f_11005ef8(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11006bf1; continue; }
  pc = 0x11006bec; continue;
 }
 0x11006bec => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x11006c23; continue;
 }
 0x11006bf1 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x11006c23; continue;
 }
 0x11006bf8 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r8(0x16u32.wrapping_add(cpu.ebx)) as i8 as i32 as u32; cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11006c08); f_11008c4c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if cpu.zf { pc = 0x11006c1e; continue; }
  pc = 0x11006c0e; continue;
 }
 0x11006c0e => {
  { cpu.and8(cpu.r8(0x13u32.wrapping_add(cpu.ebx)), 0x2u8); }
  if !cpu.zf { pc = 0x11006c1e; continue; }
  pc = 0x11006c14; continue;
 }
 0x11006c14 => {
  { let v: u16 = cpu.r16(0x12u32.wrapping_add(cpu.ebx)) | 0x10u16; cpu.w16(0x12u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x11006c23; continue;
 }
 0x11006c1e => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x11006c23; continue;
 }
 0x11006c23 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11006c28(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11006c28); }
 let mut pc: u32 = 0x11006c28;
 loop { match pc {
 0x11006c28 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x11006c4f; continue; }
  pc = 0x11006c41; continue;
 }
 0x11006c41 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.edx)), 0x0u8); }
  if cpu.zf { pc = 0x11006c4f; continue; }
  pc = 0x11006c46; continue;
 }
 0x11006c46 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u8 = 0x3au8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x11006c4f; continue;
 }
 0x11006c4f => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x11006c73; continue; }
  pc = 0x11006c53; continue;
 }
 0x11006c53 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x0u8); }
  if cpu.zf { pc = 0x11006c73; continue; }
  pc = 0x11006c58; continue;
 }
 0x11006c58 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11006c5f); f_110034d4(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.edx as u8), 0x5cu8); }
  if cpu.zf { pc = 0x11006c73; continue; }
  pc = 0x11006c6a; continue;
 }
 0x11006c6a => {
  { cpu.sub8((cpu.edx as u8), 0x2fu8); }
  if cpu.zf { pc = 0x11006c73; continue; }
  pc = 0x11006c6f; continue;
 }
 0x11006c6f => {
  { let v: u8 = 0x5cu8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x11006c73; continue;
 }
 0x11006c73 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x11006c81; continue; }
  pc = 0x11006c77; continue;
 }
 0x11006c77 => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11006c7e); f_110034d4(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x11006c81; continue;
 }
 0x11006c81 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x11006c9d; continue; }
  pc = 0x11006c85; continue;
 }
 0x11006c85 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ebx)), 0x0u8); }
  if cpu.zf { pc = 0x11006c9d; continue; }
  pc = 0x11006c8a; continue;
 }
 0x11006c8a => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ebx)), 0x2eu8); }
  if cpu.zf { pc = 0x11006c93; continue; }
  pc = 0x11006c8f; continue;
 }
 0x11006c8f => {
  { let v: u8 = 0x2eu8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  pc = 0x11006c93; continue;
 }
 0x11006c93 => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11006c9a); f_110034d4(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x11006c9d; continue;
 }
 0x11006c9d => {
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11006ca8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11006ca8); }
 let mut pc: u32 = 0x11006ca8;
 loop { match pc {
 0x11006ca8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x11006cbc; continue; }
  pc = 0x11006cb7; continue;
 }
 0x11006cb7 => {
  { let v: u32 = 0x1102acd2u32; cpu.ebx = v; }
  pc = 0x11006cbc; continue;
 }
 0x11006cbc => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x11006cc7; continue; }
  pc = 0x11006cc0; continue;
 }
 0x11006cc0 => {
  { let v: u32 = 0x11025e40u32; cpu.eax = v; }
  pc = 0x11006cc9; continue;
 }
 0x11006cc7 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  pc = 0x11006cc9; continue;
 }
 0x11006cc9 => {
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11006cd0); f_110034d4(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0x10u32.wrapping_add(cpu.ebp)) as u32; cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11006cde); f_11015780(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x11025e44u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11006cec); f_11002e80(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11006cf8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11006cf8); }
 let mut pc: u32 = 0x11006cf8;
 loop { match pc {
 0x11006cf8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  pc = 0x11006d03; continue;
 }
 0x11006d03 => {
  { let v: u16 = cpu.inc16(cpu.r16(0x0u32.wrapping_add(cpu.esi))); cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.and16((cpu.eax as u16), (cpu.eax as u16)); }
  if !cpu.zf { pc = 0x11006d13; continue; }
  pc = 0x11006d0e; continue;
 }
 0x11006d0e => {
  { let v: u16 = 0x1u16; cpu.w16(0x0u32.wrapping_add(cpu.esi), v); }
  pc = 0x11006d13; continue;
 }
 0x11006d13 => {
  { let v: u16 = cpu.r16(0x0u32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffff0000) | v as u32; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11006d1f); f_11006ca8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11006d2c); f_1100a4a0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { cpu.poll(); pc = 0x11006d03; continue; }
  pc = 0x11006d33; continue;
 }
 0x11006d33 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11006d3c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11006d3c); }
 let mut pc: u32 = 0x11006d3c;
 loop { match pc {
 0x11006d3c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11006d4b); f_11002f40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.eax, 0x6u32); }
  if (cpu.sf == cpu.of) { pc = 0x11006d58; continue; }
  pc = 0x11006d51; continue;
 }
 0x11006d51 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11006de0; continue;
 }
 0x11006d58 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(0xfffffffau32); cpu.esi = v; }
  { let v = 0x11025e4cu32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11006d6b); f_11002ee4(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11006d76; continue; }
  pc = 0x11006d72; continue;
 }
 0x11006d72 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11006de0; continue;
 }
 0x11006d76 => {
  cpu.push(0x11006d7b); f_1101b654(cpu);
  { let v: u8 = 0x2eu8; cpu.w8(0x2u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = 0x1u32; cpu.ebx = v; }
  pc = 0x11006d86; continue;
 }
 0x11006d86 => {
  { cpu.sub32(cpu.ebx, 0x2u32); }
  if !cpu.zf { pc = 0x11006d90; continue; }
  pc = 0x11006d8b; continue;
 }
 0x11006d8b => {
  { let v: u32 = 0x3u32; cpu.ebx = v; }
  pc = 0x11006d90; continue;
 }
 0x11006d90 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { cpu.sub32(cpu.eax, 0xau32); }
  if (cpu.sf == cpu.of) { pc = 0x11006da0; continue; }
  pc = 0x11006d9c; continue;
 }
 0x11006d9c => {
  { let v: u8 = 0x30u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = 0x11006da2; continue;
 }
 0x11006da0 => {
  { let v: u8 = 0x57u8; cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  pc = 0x11006da2; continue;
 }
 0x11006da2 => {
  { let v: u8 = (cpu.edx as u8).wrapping_add((cpu.ecx as u8)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(1)), v); }
  { let v: u32 = cpu.sar32(cpu.edi, 5u32); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x6u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x11006d86; continue; }
  pc = 0x11006db0; continue;
 }
 0x11006db0 => {
  { let v: u32 = 0x60u32; cpu.ebx = v; }
  pc = 0x11006db5; continue;
 }
 0x11006db5 => {
  { cpu.sub32(cpu.ebx, 0x60u32); }
  if !cpu.zf { pc = 0x11006dbe; continue; }
  pc = 0x11006dba; continue;
 }
 0x11006dba => {
  { let v: u8 = 0x30u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x11006dc0; continue;
 }
 0x11006dbe => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  pc = 0x11006dc0; continue;
 }
 0x11006dc0 => {
  { let v: u8 = (cpu.eax as u8); cpu.w8(0x0u32.wrapping_add(cpu.esi), v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11006dcd); f_1100a4a0(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x11006dd8; continue; }
  pc = 0x11006dd3; continue;
 }
 0x11006dd3 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x11006de0; continue;
 }
 0x11006dd8 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x7au32); }
  if (cpu.zf || cpu.sf != cpu.of) { cpu.poll(); pc = 0x11006db5; continue; }
  pc = 0x11006dde; continue;
 }
 0x11006dde => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11006de0; continue;
 }
 0x11006de0 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11006de8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11006de8); }
 let mut pc: u32 = 0x11006de8;
 loop { match pc {
 0x11006de8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x11028340u32); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0x11025f18u32)); }
  if (cpu.sf == cpu.of) { pc = 0x11006e10; continue; }
  pc = 0x11006dfd; continue;
 }
 0x11006dfd => {
  { cpu.and32(cpu.edx, cpu.edx); }
  if (cpu.sf != cpu.of) { pc = 0x11006e10; continue; }
  pc = 0x11006e01; continue;
 }
 0x11006e01 => {
  { let v: u32 = cpu.r32(0x11028340u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x11025e54u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.ebx = v; }
  pc = 0x11006e15; continue;
 }
 0x11006e10 => {
  { let v: u32 = 0x110262bau32; cpu.ebx = v; }
  pc = 0x11006e15; continue;
 }
 0x11006e15 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x11006e3e; continue; }
  pc = 0x11006e19; continue;
 }
 0x11006e19 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.eax)), 0x0u8); }
  if cpu.zf { pc = 0x11006e3e; continue; }
  pc = 0x11006e1e; continue;
 }
 0x11006e1e => {
  { let v = 0x110258ecu32; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11006e29); f_11006484(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x110258ecu32; cpu.push(v); }
  { let v = 0x110262c8u32; cpu.push(v); }
  cpu.push(0x11006e3b); f_11006484(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x11006e3e; continue;
 }
 0x11006e3e => {
  { let v = 0x110258ecu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11006e49); f_11006484(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v = 0x110258ecu32; cpu.push(v); }
  { let v = 0x110262cbu32; cpu.push(v); }
  cpu.push(0x11006e5b); f_11006484(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11006e64(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11006e64); }
 let mut pc: u32 = 0x11006e64;
 loop { match pc {
 0x11006e64 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x110258d4u32; cpu.push(v); }
  { let v = 0x110063b0u32; cpu.push(v); }
  cpu.push(0x11006e7e); f_11007f2c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11006e84(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11006e84); }
 let mut pc: u32 = 0x11006e84;
 loop { match pc {
 0x11006e84 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if !cpu.zf { pc = 0x11006e94; continue; }
  pc = 0x11006e90; continue;
 }
 0x11006e90 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x11006ece; continue;
 }
 0x11006e94 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11006e9a); f_11002f40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v = 0x110258d4u32; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11006ea9); f_110063b0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if !cpu.zf { pc = 0x11006ecb; continue; }
  pc = 0x11006eb0; continue;
 }
 0x11006eb0 => {
  { let v = 0x110258d4u32; cpu.push(v); }
  { let v = 0xau32; cpu.push(v); }
  cpu.push(0x11006ebc); f_11006b34(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.eax, 0xau32); }
  if !cpu.zf { pc = 0x11006ecb; continue; }
  pc = 0x11006ec4; continue;
 }
 0x11006ec4 => {
  { let v: u32 = 0xau32; cpu.eax = v; }
  pc = 0x11006ece; continue;
 }
 0x11006ecb => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x11006ece; continue;
 }
 0x11006ece => {
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11006ed4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11006ed4); }
 let mut pc: u32 = 0x11006ed4;
 loop { match pc {
 0x11006ed4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.ebx = v; }
  pc = 0x11006ee2; continue;
 }
 0x11006ee2 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x8u32.wrapping_add(cpu.esi))); cpu.w32(0x8u32.wrapping_add(cpu.esi), v); }
  if !cpu.sf { pc = 0x11006ef5; continue; }
  pc = 0x11006ee7; continue;
 }
 0x11006ee7 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0x0u32.wrapping_add(cpu.esi))); cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u8 = (cpu.edx as u8); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  pc = 0x11006f01; continue;
 }
 0x11006ef5 => {
  { let v = cpu.esi; cpu.push(v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11006efe); f_11008700(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  pc = 0x11006f01; continue;
 }
 0x11006f01 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { pc = 0x11006f09; continue; }
  pc = 0x11006f04; continue;
 }
 0x11006f04 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x11006f13; continue;
 }
 0x11006f09 => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.edi, 0x4u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x11006ee2; continue; }
  pc = 0x11006f10; continue;
 }
 0x11006f10 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x11006f13; continue;
 }
 0x11006f13 => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11006f18(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11006f18); }
 let mut pc: u32 = 0x11006f18;
 loop { match pc {
 0x11006f18 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = 0x0u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11006f29); f_110066dc(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11006f36; continue; }
  pc = 0x11006f30; continue;
 }
 0x11006f30 => {
  { let v: u16 = cpu.and16(cpu.r16(0x12u32.wrapping_add(cpu.ebx)), 0xffefu16); cpu.w16(0x12u32.wrapping_add(cpu.ebx), v); }
  pc = 0x11006f36; continue;
 }
 0x11006f36 => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11006f3c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11006f3c); }
 let mut pc: u32 = 0x11006f3c;
 loop { match pc {
 0x11006f3c => {
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = 0x110258bcu32; cpu.ebx = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x11006f61; continue;
 }
 0x11006f4a => {
  { cpu.sub16(cpu.r16(0x10u32.wrapping_add(cpu.ebx)), 0x0u16); }
  if cpu.zf { pc = 0x11006f5d; continue; }
  pc = 0x11006f51; continue;
 }
 0x11006f51 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11006f57); f_11005e64(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x11006f5d; continue; }
  pc = 0x11006f5c; continue;
 }
 0x11006f5c => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x11006f5d; continue;
 }
 0x11006f5d => {
  { let v: u32 = cpu.ebx.wrapping_add(0x18u32); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x11006f61; continue;
 }
 0x11006f61 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x11025d6cu32)); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x11006f4a; continue; }
  pc = 0x11006f69; continue;
 }
 0x11006f69 => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11006f70(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11006f70); }
 let mut pc: u32 = 0x11006f70;
 loop { match pc {
 0x11006f70 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0xcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x110258bcu32; cpu.push(v); }
  { let v = 0x11007e20u32; cpu.push(v); }
  { let v = 0x11006a64u32; cpu.push(v); }
  cpu.push(0x11006f8f); f_11006f94(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11006f94(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11006f94); }
 let mut pc: u32 = 0x11006f94;
 loop { match pc {
 0x11006f94 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffb0u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11006faa; continue;
 }
 0x11006faa => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffe7u32.wrapping_add(cpu.ebp), v); }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x11006fbc; continue; }
  pc = 0x11006fb4; continue;
 }
 0x11006fb4 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x11007522; continue;
 }
 0x11006fbc => {
  { cpu.sub8(cpu.r8(0xffffffe7u32.wrapping_add(cpu.ebp)), 0x25u8); }
  if !cpu.zf { pc = 0x11006fd1; continue; }
  pc = 0x11006fc2; continue;
 }
 0x11006fc2 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0xffffffe7u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub8((cpu.edx as u8), 0x25u8); }
  if !cpu.zf { pc = 0x11007053; continue; }
  pc = 0x11006fd1; continue;
 }
 0x11006fd1 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(0x11006fdb); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub8((cpu.eax as u8), 0xffu8); }
  if cpu.zf { pc = 0x11007508; continue; }
  pc = 0x11006fe6; continue;
 }
 0x11006fe6 => {
  { cpu.and8(cpu.r8(0xffffffe7u32.wrapping_add(cpu.ebp)), 0x80u8); }
  if !cpu.zf { pc = 0x11007037; continue; }
  pc = 0x11006fec; continue;
 }
 0x11006fec => {
  { let v: u32 = cpu.r8(0xffffffe7u32.wrapping_add(cpu.ebp)) as i8 as i32 as u32; cpu.edx = v; }
  { cpu.sub8(cpu.r8(0x110262d0u32.wrapping_add(cpu.edx)), 0x1u8); }
  if !cpu.zf { pc = 0x11007037; continue; }
  pc = 0x11006ff9; continue;
 }
 0x11006ff9 => {
  pc = 0x11007010; continue;
 }
 0x11006ffb => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(0x11007005); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub8((cpu.eax as u8), 0xffu8); }
  if cpu.zf { pc = 0x11007508; continue; }
  pc = 0x11007010; continue;
 }
 0x11007010 => {
  { cpu.and8((cpu.ebx as u8), 0x80u8); }
  if !cpu.zf { pc = 0x11007021; continue; }
  pc = 0x11007015; continue;
 }
 0x11007015 => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.edx = v; }
  { cpu.sub8(cpu.r8(0x110262d0u32.wrapping_add(cpu.edx)), 0x1u8); }
  if cpu.zf { cpu.poll(); pc = 0x11006ffb; continue; }
  pc = 0x11007021; continue;
 }
 0x11007021 => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(0x1100702c); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x11006faa; continue;
 }
 0x11007037 => {
  { cpu.sub8((cpu.ebx as u8), cpu.r8(0xffffffe7u32.wrapping_add(cpu.ebp))); }
  if cpu.zf { cpu.poll(); pc = 0x11006faa; continue; }
  pc = 0x11007040; continue;
 }
 0x11007040 => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(0x1100704b); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x1100751f; continue;
 }
 0x11007053 => {
  { let v: u8 = 0x20u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi | 0xffffffffu32; cpu.edi = v; }
  pc = 0x1100705a; continue;
 }
 0x1100705a => {
  { cpu.and8(cpu.r8(0xffffffe7u32.wrapping_add(cpu.ebp)), 0x80u8); }
  if cpu.zf { pc = 0x11007067; continue; }
  pc = 0x11007060; continue;
 }
 0x11007060 => {
  { let v: u32 = 0x2u32; cpu.eax = v; }
  pc = 0x11007072; continue;
 }
 0x11007067 => {
  { let v: u32 = cpu.r8(0xffffffe7u32.wrapping_add(cpu.ebp)) as i8 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r8(0x110262d0u32.wrapping_add(cpu.edx)) as i8 as i32 as u32; cpu.eax = v; }
  pc = 0x11007072; continue;
 }
 0x11007072 => {
  { cpu.sub32(cpu.eax, 0x15u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11007185; continue; }
  pc = 0x1100707b; continue;
 }
 0x1100707b => {
  cpu.poll(); pc = cpu.r32(0x11007082u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x110070da => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)) | 0x1u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0xffffffe7u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x1100705a; continue;
 }
 0x110070e9 => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)) | 0x2u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffe7u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x1100705a; continue;
 }
 0x110070f8 => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)) | 0x4u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xffffffe7u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x1100705a; continue;
 }
 0x11007107 => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)) | 0x8u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0xffffffe7u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x1100705a; continue;
 }
 0x11007116 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.sf == cpu.of) { pc = 0x11007123; continue; }
  pc = 0x1100711a; continue;
 }
 0x1100711a => {
  { let v: u32 = cpu.r8(0xffffffe7u32.wrapping_add(cpu.ebp)) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xffffffd0u32); cpu.ecx = v; }
  pc = 0x11007133; continue;
 }
 0x11007123 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = cpu.r8(0xffffffe7u32.wrapping_add(cpu.ebp)) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xffffffd0u32); cpu.ecx = v; }
  pc = 0x11007133; continue;
 }
 0x11007133 => {
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0xffffffe7u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  cpu.poll(); pc = 0x1100705a; continue;
 }
 0x11007140 => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)) & 0xdfu8; cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xffffffe7u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x1100705a; continue;
 }
 0x1100714f => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)) | 0x20u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0xffffffe7u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x1100705a; continue;
 }
 0x1100715e => {
  { let v: u32 = 0xau32; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11007185; continue;
 }
 0x11007167 => {
  { let v: u32 = 0x8u32; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11007185; continue;
 }
 0x11007170 => {
  { let v: u32 = 0x10u32; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11007185; continue;
 }
 0x11007179 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11007185; continue;
 }
 0x11007180 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x110071c0; continue;
 }
 0x11007185 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi & 0x7fffu32; cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110071a9); f_1100752c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.sf != cpu.of) { pc = 0x11007508; continue; }
  pc = 0x110071b6; continue;
 }
 0x110071b6 => {
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1100751f; continue; }
  pc = 0x110071c0; continue;
 }
 0x110071c0 => {
  { cpu.sub8(cpu.r8(0xffffffe7u32.wrapping_add(cpu.ebp)), 0x41u8); }
  if (cpu.sf != cpu.of) { pc = 0x110071d6; continue; }
  pc = 0x110071c6; continue;
 }
 0x110071c6 => {
  { cpu.sub8(cpu.r8(0xffffffe7u32.wrapping_add(cpu.ebp)), 0x5au8); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x110071d6; continue; }
  pc = 0x110071cc; continue;
 }
 0x110071cc => {
  { cpu.sub8(cpu.r8(0xffffffe7u32.wrapping_add(cpu.ebp)), 0x58u8); }
  if cpu.zf { pc = 0x110071d6; continue; }
  pc = 0x110071d2; continue;
 }
 0x110071d2 => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)) | 0x4u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  pc = 0x110071d6; continue;
 }
 0x110071d6 => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.edx as u8), 0x1u8); }
  if !cpu.zf { cpu.poll(); pc = 0x11006faa; continue; }
  pc = 0x110071e2; continue;
 }
 0x110071e2 => {
  { cpu.and8((cpu.edx as u8), 0x4u8); }
  if cpu.zf { pc = 0x110071f5; continue; }
  pc = 0x110071e7; continue;
 }
 0x110071e7 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)).wrapping_add(0x4u32); cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x11007215; continue;
 }
 0x110071f5 => {
  { cpu.and8((cpu.edx as u8), 0x2u8); }
  if cpu.zf { pc = 0x11007209; continue; }
  pc = 0x110071fa; continue;
 }
 0x110071fa => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)).wrapping_add(0x4u32); cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x11007215; continue;
 }
 0x11007209 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)).wrapping_add(0x4u32); cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x11007215; continue;
 }
 0x11007215 => {
  { cpu.sub8(cpu.r8(0xffffffe7u32.wrapping_add(cpu.ebp)), 0x6eu8); }
  if cpu.zf { cpu.poll(); pc = 0x11006faa; continue; }
  pc = 0x1100721f; continue;
 }
 0x1100721f => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x11006faa; continue;
 }
 0x11007227 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x8u32; cpu.push(v); }
  { let v = 0x10u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11007244); f_1100752c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1100751f; continue; }
  pc = 0x11007251; continue;
 }
 0x11007251 => {
  { cpu.and8(cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if !cpu.zf { cpu.poll(); pc = 0x11006faa; continue; }
  pc = 0x1100725b; continue;
 }
 0x1100725b => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)).wrapping_add(0x4u32); cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x11006faa; continue;
 }
 0x1100726f => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.edi & 0x7fffu32; cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0xffffffd4u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11007293); f_11013ff4(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.sf != cpu.of) { pc = 0x11007508; continue; }
  pc = 0x110072a0; continue;
 }
 0x110072a0 => {
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1100751f; continue; }
  pc = 0x110072aa; continue;
 }
 0x110072aa => {
  { cpu.and8(cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if !cpu.zf { cpu.poll(); pc = 0x11006faa; continue; }
  pc = 0x110072b4; continue;
 }
 0x110072b4 => {
  { let v: u32 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)) as i8 as i32 as u32; cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)).wrapping_add(0x4u32); cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0xffffffd4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110072cd); f_11013ffa(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x11006faa; continue;
 }
 0x110072d8 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(0x110072e2); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub8((cpu.eax as u8), 0xffu8); }
  if cpu.zf { pc = 0x11007508; continue; }
  pc = 0x110072ed; continue;
 }
 0x110072ed => {
  { cpu.and8((cpu.ebx as u8), 0x80u8); }
  if !cpu.zf { pc = 0x110072fe; continue; }
  pc = 0x110072f2; continue;
 }
 0x110072f2 => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.edx = v; }
  { cpu.sub8(cpu.r8(0x110262d0u32.wrapping_add(cpu.edx)), 0x1u8); }
  if cpu.zf { cpu.poll(); pc = 0x110072d8; continue; }
  pc = 0x110072fe; continue;
 }
 0x110072fe => {
  { cpu.and8(cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if !cpu.zf { pc = 0x11007314; continue; }
  pc = 0x11007304; continue;
 }
 0x11007304 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)).wrapping_add(0x4u32); cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11007314; continue;
 }
 0x11007314 => {
  { cpu.sub32(cpu.edi, 0xffffffffu32); }
  if !cpu.zf { pc = 0x1100731e; continue; }
  pc = 0x11007319; continue;
 }
 0x11007319 => {
  { let v: u32 = 0x7fffu32; cpu.edi = v; }
  pc = 0x1100731e; continue;
 }
 0x1100731e => {
  { cpu.and8(cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if !cpu.zf { pc = 0x1100732c; continue; }
  pc = 0x11007324; continue;
 }
 0x11007324 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1100732c; continue;
 }
 0x1100732c => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(0x11007336); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub8((cpu.ebx as u8), 0xffu8); }
  if cpu.zf { pc = 0x11007358; continue; }
  pc = 0x1100733e; continue;
 }
 0x1100733e => {
  { cpu.and8((cpu.ebx as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x11007358; continue; }
  pc = 0x11007342; continue;
 }
 0x11007342 => {
  { cpu.and8((cpu.ebx as u8), 0x80u8); }
  if !cpu.zf { pc = 0x11007353; continue; }
  pc = 0x11007347; continue;
 }
 0x11007347 => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x110262d0u32.wrapping_add(cpu.eax)), 0x1u8); }
  if cpu.zf { pc = 0x11007358; continue; }
  pc = 0x11007353; continue;
 }
 0x11007353 => {
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (!cpu.zf && cpu.sf == cpu.of) { cpu.poll(); pc = 0x1100731e; continue; }
  pc = 0x11007358; continue;
 }
 0x11007358 => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(0x11007363); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and8(cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if !cpu.zf { cpu.poll(); pc = 0x11006faa; continue; }
  pc = 0x11007373; continue;
 }
 0x11007373 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.poll(); pc = 0x11006faa; continue;
 }
 0x1100737e => {
  { cpu.and8(cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if !cpu.zf { pc = 0x11007391; continue; }
  pc = 0x11007384; continue;
 }
 0x11007384 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)).wrapping_add(0x4u32); cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11007391; continue;
 }
 0x11007391 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.sf == cpu.of) { pc = 0x1100739a; continue; }
  pc = 0x11007395; continue;
 }
 0x11007395 => {
  { let v: u32 = 0x1u32; cpu.edi = v; }
  pc = 0x1100739a; continue;
 }
 0x1100739a => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x110073c6; continue; }
  pc = 0x1100739e; continue;
 }
 0x1100739e => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(0x110073a8); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub8((cpu.eax as u8), 0xffu8); }
  if cpu.zf { pc = 0x11007508; continue; }
  pc = 0x110073b3; continue;
 }
 0x110073b3 => {
  { cpu.and8(cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if !cpu.zf { pc = 0x110073c1; continue; }
  pc = 0x110073b9; continue;
 }
 0x110073b9 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110073c1; continue;
 }
 0x110073c1 => {
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (!cpu.zf && cpu.sf == cpu.of) { cpu.poll(); pc = 0x1100739e; continue; }
  pc = 0x110073c6; continue;
 }
 0x110073c6 => {
  { cpu.and8(cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if !cpu.zf { cpu.poll(); pc = 0x11006faa; continue; }
  pc = 0x110073d0; continue;
 }
 0x110073d0 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x11006faa; continue;
 }
 0x110073d8 => {
  { let v = 0x20u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0xffffffb0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110073e5); f_11002b9c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub8((cpu.ebx as u8), 0x5eu8); }
  if !cpu.zf { pc = 0x110073ff; continue; }
  pc = 0x110073f5; continue;
 }
 0x110073f5 => {
  { let v: u32 = 0x1u32; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x110073ff; continue;
 }
 0x110073ff => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0xffffffe7u32.wrapping_add(cpu.ebp), v); }
  { cpu.and8((cpu.ebx as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x1100751f; continue; }
  pc = 0x1100740a; continue;
 }
 0x1100740a => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x7u32; cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.shl8((cpu.edx as u8), (cpu.ecx & 0xff)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.sar32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0xffffffb0u32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(1))) | (cpu.edx as u8); cpu.w8(0xffffffb0u32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub8((cpu.ebx as u8), 0x5du8); }
  if cpu.zf { pc = 0x11007461; continue; }
  pc = 0x11007428; continue;
 }
 0x11007428 => {
  { cpu.sub8((cpu.ebx as u8), 0x2du8); }
  if !cpu.zf { cpu.poll(); pc = 0x110073ff; continue; }
  pc = 0x1100742d; continue;
 }
 0x1100742d => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), cpu.r8(0xffffffe7u32.wrapping_add(cpu.ebp))); }
  if (cpu.zf || cpu.sf != cpu.of) { cpu.poll(); pc = 0x110073ff; continue; }
  pc = 0x11007434; continue;
 }
 0x11007434 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x5du8); }
  if cpu.zf { cpu.poll(); pc = 0x110073ff; continue; }
  pc = 0x11007439; continue;
 }
 0x11007439 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x11007455; continue;
 }
 0x1100743e => {
  { let v: u32 = cpu.r8(0xffffffe7u32.wrapping_add(cpu.ebp)) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x7u32; cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.shl8((cpu.edx as u8), (cpu.ecx & 0xff)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.sar32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0xffffffb0u32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(1))) | (cpu.edx as u8); cpu.w8(0xffffffb0u32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  pc = 0x11007455; continue;
 }
 0x11007455 => {
  { let v: u8 = cpu.inc8(cpu.r8(0xffffffe7u32.wrapping_add(cpu.ebp))); cpu.w8(0xffffffe7u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0xffffffe7u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ebx as u8), (cpu.eax as u8)); }
  if (!cpu.zf && cpu.sf == cpu.of) { cpu.poll(); pc = 0x1100743e; continue; }
  pc = 0x1100745f; continue;
 }
 0x1100745f => {
  cpu.poll(); pc = 0x110073ff; continue;
 }
 0x11007461 => {
  { cpu.sub32(cpu.edi, 0xffffffffu32); }
  if !cpu.zf { pc = 0x1100746b; continue; }
  pc = 0x11007466; continue;
 }
 0x11007466 => {
  { let v: u32 = 0x7fffu32; cpu.edi = v; }
  pc = 0x1100746b; continue;
 }
 0x1100746b => {
  { cpu.and8(cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if !cpu.zf { pc = 0x1100747e; continue; }
  pc = 0x11007471; continue;
 }
 0x11007471 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)).wrapping_add(0x4u32); cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1100747e; continue;
 }
 0x1100747e => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110074ce; continue;
 }
 0x11007485 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(0x1100748f); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub8((cpu.eax as u8), 0xffu8); }
  if cpu.zf { pc = 0x110074d1; continue; }
  pc = 0x11007496; continue;
 }
 0x11007496 => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x7u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = cpu.r8(0xffffffb0u32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(1))) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.edx, cpu.eax); cpu.edx = v; }
  { let v: u8 = (!cpu.zf) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp))); }
  if cpu.zf { pc = 0x110074d1; continue; }
  pc = 0x110074bd; continue;
 }
 0x110074bd => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  { cpu.and8(cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if !cpu.zf { pc = 0x110074ce; continue; }
  pc = 0x110074c6; continue;
 }
 0x110074c6 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110074ce; continue;
 }
 0x110074ce => {
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  if !cpu.sf { cpu.poll(); pc = 0x11007485; continue; }
  pc = 0x110074d1; continue;
 }
 0x110074d1 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x110074e6; continue; }
  pc = 0x110074d5; continue;
 }
 0x110074d5 => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(0x110074e0); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110074e6; continue;
 }
 0x110074e6 => {
  { cpu.sub32(cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x110074fe; continue; }
  pc = 0x110074ec; continue;
 }
 0x110074ec => {
  { cpu.and8(cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if !cpu.zf { pc = 0x110074fe; continue; }
  pc = 0x110074f2; continue;
 }
 0x110074f2 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110074fe; continue;
 }
 0x110074fe => {
  { cpu.sub8((cpu.ebx as u8), 0xffu8); }
  if cpu.zf { pc = 0x11007508; continue; }
  pc = 0x11007503; continue;
 }
 0x11007503 => {
  cpu.poll(); pc = 0x11006faa; continue;
 }
 0x11007508 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(0x11007511); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x1100751f; continue; }
  pc = 0x1100751a; continue;
 }
 0x1100751a => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x11007522; continue;
 }
 0x1100751f => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x11007522; continue;
 }
 0x11007522 => {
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
pub fn f_11007082(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11007082); }
 let mut pc: u32 = 0x11007082;
 loop { match pc {
 0x11006faa => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffe7u32.wrapping_add(cpu.ebp), v); }
  { cpu.and8((cpu.ecx as u8), (cpu.ecx as u8)); }
  if !cpu.zf { pc = 0x11006fbc; continue; }
  pc = 0x11006fb4; continue;
 }
 0x11006fb4 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x11007522; continue;
 }
 0x11006fbc => {
  { cpu.sub8(cpu.r8(0xffffffe7u32.wrapping_add(cpu.ebp)), 0x25u8); }
  if !cpu.zf { pc = 0x11006fd1; continue; }
  pc = 0x11006fc2; continue;
 }
 0x11006fc2 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0xffffffe7u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub8((cpu.edx as u8), 0x25u8); }
  if !cpu.zf { pc = 0x11007053; continue; }
  pc = 0x11006fd1; continue;
 }
 0x11006fd1 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(0x11006fdb); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub8((cpu.eax as u8), 0xffu8); }
  if cpu.zf { pc = 0x11007508; continue; }
  pc = 0x11006fe6; continue;
 }
 0x11006fe6 => {
  { cpu.and8(cpu.r8(0xffffffe7u32.wrapping_add(cpu.ebp)), 0x80u8); }
  if !cpu.zf { pc = 0x11007037; continue; }
  pc = 0x11006fec; continue;
 }
 0x11006fec => {
  { let v: u32 = cpu.r8(0xffffffe7u32.wrapping_add(cpu.ebp)) as i8 as i32 as u32; cpu.edx = v; }
  { cpu.sub8(cpu.r8(0x110262d0u32.wrapping_add(cpu.edx)), 0x1u8); }
  if !cpu.zf { pc = 0x11007037; continue; }
  pc = 0x11006ff9; continue;
 }
 0x11006ff9 => {
  pc = 0x11007010; continue;
 }
 0x11006ffb => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(0x11007005); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub8((cpu.eax as u8), 0xffu8); }
  if cpu.zf { pc = 0x11007508; continue; }
  pc = 0x11007010; continue;
 }
 0x11007010 => {
  { cpu.and8((cpu.ebx as u8), 0x80u8); }
  if !cpu.zf { pc = 0x11007021; continue; }
  pc = 0x11007015; continue;
 }
 0x11007015 => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.edx = v; }
  { cpu.sub8(cpu.r8(0x110262d0u32.wrapping_add(cpu.edx)), 0x1u8); }
  if cpu.zf { cpu.poll(); pc = 0x11006ffb; continue; }
  pc = 0x11007021; continue;
 }
 0x11007021 => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(0x1100702c); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x11006faa; continue;
 }
 0x11007037 => {
  { cpu.sub8((cpu.ebx as u8), cpu.r8(0xffffffe7u32.wrapping_add(cpu.ebp))); }
  if cpu.zf { cpu.poll(); pc = 0x11006faa; continue; }
  pc = 0x11007040; continue;
 }
 0x11007040 => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(0x1100704b); cpu.call(t);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  pc = 0x1100751f; continue;
 }
 0x11007053 => {
  { let v: u8 = 0x20u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi | 0xffffffffu32; cpu.edi = v; }
  pc = 0x1100705a; continue;
 }
 0x1100705a => {
  { cpu.and8(cpu.r8(0xffffffe7u32.wrapping_add(cpu.ebp)), 0x80u8); }
  if cpu.zf { pc = 0x11007067; continue; }
  pc = 0x11007060; continue;
 }
 0x11007060 => {
  { let v: u32 = 0x2u32; cpu.eax = v; }
  pc = 0x11007072; continue;
 }
 0x11007067 => {
  { let v: u32 = cpu.r8(0xffffffe7u32.wrapping_add(cpu.ebp)) as i8 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r8(0x110262d0u32.wrapping_add(cpu.edx)) as i8 as i32 as u32; cpu.eax = v; }
  pc = 0x11007072; continue;
 }
 0x11007072 => {
  { cpu.sub32(cpu.eax, 0x15u32); }
  if (!cpu.cf && !cpu.zf) { pc = 0x11007185; continue; }
  pc = 0x1100707b; continue;
 }
 0x1100707b => {
  cpu.poll(); pc = cpu.r32(0x11007082u32.wrapping_add(cpu.eax.wrapping_mul(4))); continue;
 }
 0x11007082 => {
  { cpu.and32(cpu.r32(0x0u32.wrapping_add(cpu.ecx)), cpu.esi); }
  { let v: u32 = cpu.adc32(cpu.r32(0x1f110071u32.wrapping_add(cpu.ebp)), cpu.eax); cpu.w32(0x1f110071u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x1100708d; continue; }
  pc = 0x1100708d; continue;
 }
 0x1100708d => {
  { let v: u32 = cpu.adc32(cpu.r32(0xda110071u32.wrapping_add(cpu.ebp)), cpu.eax); cpu.w32(0xda110071u32.wrapping_add(cpu.ebp), v); }
  if cpu.of { pc = 0x11007095; continue; }
  pc = 0x11007095; continue;
 }
 0x11007095 => {
  { let v: u32 = cpu.adc32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.edx); cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  if !cpu.of { pc = 0x11007099; continue; }
  pc = 0x11007099; continue;
 }
 0x11007099 => {
  { let v: u32 = cpu.adc32(cpu.r32(0x73u32.wrapping_add(cpu.esi)), cpu.edi); cpu.w32(0x73u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), (cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  if !cpu.of { pc = 0x110070a1; continue; }
  pc = 0x110070a1; continue;
 }
 0x110070a1 => {
  { let v: u32 = cpu.adc32(cpu.r32(0x71u32.wrapping_add(cpu.esi)), cpu.ebx); cpu.w32(0x71u32.wrapping_add(cpu.esi), v); }
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), (cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  if !cpu.sf { pc = 0x11007119; continue; }
  pc = 0x110070a8; continue;
 }
 0x110070a8 => {
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), (cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  cpu.unimplemented(0x110070aa, "Outsd");
  if cpu.cf { pc = 0x110070ad; continue; }
  pc = 0x110070ad; continue;
 }
 0x110070ad => {
  { let v: u32 = cpu.adc32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), cpu.eax); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  if !cpu.of { pc = 0x110070b1; continue; }
  pc = 0x110070b1; continue;
 }
 0x110070b1 => {
  { let v: u32 = cpu.adc32(cpu.ecx, cpu.ebp); cpu.ecx = v; }
  if cpu.of { pc = 0x110070b5; continue; }
  pc = 0x110070b5; continue;
 }
 0x110070b5 => {
  { let v: u32 = cpu.adc32(cpu.eax, cpu.edi); cpu.eax = v; }
  if cpu.of { pc = 0x110070b9; continue; }
  pc = 0x110070b9; continue;
 }
 0x110070b9 => {
  { let v: u32 = cpu.adc32(cpu.r32(0x71u32.wrapping_add(cpu.edi)), cpu.esp); cpu.w32(0x71u32.wrapping_add(cpu.edi), v); }
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), (cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v = cpu.st(0) / cpu.rf32(0x0u32.wrapping_add(cpu.edx)); cpu.set_st(0, v); }
  { let v: u32 = cpu.adc32(cpu.eax, cpu.ebx); cpu.eax = v; }
  if !cpu.cf { pc = 0x110070c5; continue; }
  pc = 0x110070c5; continue;
 }
 0x110070c5 => {
  { let v: u32 = cpu.adc32(cpu.r32(0x70110071u32.wrapping_add(cpu.eax)), cpu.eax); cpu.w32(0x70110071u32.wrapping_add(cpu.eax), v); }
  if !cpu.of { pc = 0x110070cd; continue; }
  pc = 0x110070cd; continue;
 }
 0x110070cd => {
  { let v: u32 = cpu.adc32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), cpu.esp); cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  if cpu.cf { pc = 0x110070d1; continue; }
  pc = 0x110070d1; continue;
 }
 0x110070d1 => {
  { let v: u32 = cpu.adc32(cpu.r32(0x71u32.wrapping_add(cpu.eax)), cpu.eax); cpu.w32(0x71u32.wrapping_add(cpu.eax), v); }
  { let v: u8 = cpu.add8(cpu.r8(0x0u32.wrapping_add(cpu.ecx)), (cpu.edx as u8)); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  if !cpu.of { pc = 0x110070d9; continue; }
  pc = 0x110070d9; continue;
 }
 0x110070d9 => {
  { let v: u32 = cpu.adc32(cpu.r32(0x8a01ff4du32.wrapping_add(cpu.eax)), cpu.eax); cpu.w32(0x8a01ff4du32.wrapping_add(cpu.eax), v); }
  { cpu.push(0x2b); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0xffffffe7u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x1100705a; continue;
 }
 0x110070da => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)) | 0x1u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0xffffffe7u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x1100705a; continue;
 }
 0x110070e9 => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)) | 0x2u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffe7u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x1100705a; continue;
 }
 0x110070f8 => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)) | 0x4u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xffffffe7u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x1100705a; continue;
 }
 0x11007107 => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)) | 0x8u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0xffffffe7u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x1100705a; continue;
 }
 0x11007116 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.sf == cpu.of) { pc = 0x11007123; continue; }
  pc = 0x1100711a; continue;
 }
 0x11007119 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)) | cpu.ecx; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = 0xc183e74du32; cpu.esi = v; }
  { let v: u8 = cpu.shr8((cpu.ebx as u8), 1u32); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.adc8(cpu.r8(0x8dc903cfu32.wrapping_add(cpu.ebx)), (cpu.ecx as u8)); cpu.w8(0x8dc903cfu32.wrapping_add(cpu.ebx), v); }
  { let v: u8 = (cpu.eax as u8) | 0x89u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r8(0xffffffe7u32.wrapping_add(cpu.ebp)) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xffffffd0u32); cpu.ecx = v; }
  pc = 0x11007133; continue;
 }
 0x1100711a => {
  { let v: u32 = cpu.r8(0xffffffe7u32.wrapping_add(cpu.ebp)) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xffffffd0u32); cpu.ecx = v; }
  pc = 0x11007133; continue;
 }
 0x11007123 => {
  { let v: u32 = cpu.edi; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(4)); cpu.ecx = v; }
  { let v: u32 = cpu.r8(0xffffffe7u32.wrapping_add(cpu.ebp)) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0xffffffd0u32); cpu.ecx = v; }
  pc = 0x11007133; continue;
 }
 0x11007133 => {
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0xffffffe7u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  cpu.poll(); pc = 0x1100705a; continue;
 }
 0x11007140 => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)) & 0xdfu8; cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xffffffe7u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x1100705a; continue;
 }
 0x1100714f => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)) | 0x20u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u8 = (cpu.edx as u8); cpu.w8(0xffffffe7u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x1100705a; continue;
 }
 0x1100715e => {
  { let v: u32 = 0xau32; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11007185; continue;
 }
 0x11007167 => {
  { let v: u32 = 0x8u32; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11007185; continue;
 }
 0x11007170 => {
  { let v: u32 = 0x10u32; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11007185; continue;
 }
 0x11007179 => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11007185; continue;
 }
 0x11007180 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x110071c0; continue;
 }
 0x11007185 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.edi & 0x7fffu32; cpu.edi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110071a9); f_1100752c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.sf != cpu.of) { pc = 0x11007508; continue; }
  pc = 0x110071b6; continue;
 }
 0x110071b6 => {
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1100751f; continue; }
  pc = 0x110071c0; continue;
 }
 0x110071c0 => {
  { cpu.sub8(cpu.r8(0xffffffe7u32.wrapping_add(cpu.ebp)), 0x41u8); }
  if (cpu.sf != cpu.of) { pc = 0x110071d6; continue; }
  pc = 0x110071c6; continue;
 }
 0x110071c6 => {
  { cpu.sub8(cpu.r8(0xffffffe7u32.wrapping_add(cpu.ebp)), 0x5au8); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x110071d6; continue; }
  pc = 0x110071cc; continue;
 }
 0x110071cc => {
  { cpu.sub8(cpu.r8(0xffffffe7u32.wrapping_add(cpu.ebp)), 0x58u8); }
  if cpu.zf { pc = 0x110071d6; continue; }
  pc = 0x110071d2; continue;
 }
 0x110071d2 => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)) | 0x4u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  pc = 0x110071d6; continue;
 }
 0x110071d6 => {
  { let v: u8 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.edx as u8), 0x1u8); }
  if !cpu.zf { cpu.poll(); pc = 0x11006faa; continue; }
  pc = 0x110071e2; continue;
 }
 0x110071e2 => {
  { cpu.and8((cpu.edx as u8), 0x4u8); }
  if cpu.zf { pc = 0x110071f5; continue; }
  pc = 0x110071e7; continue;
 }
 0x110071e7 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)).wrapping_add(0x4u32); cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x11007215; continue;
 }
 0x110071f5 => {
  { cpu.and8((cpu.edx as u8), 0x2u8); }
  if cpu.zf { pc = 0x11007209; continue; }
  pc = 0x110071fa; continue;
 }
 0x110071fa => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)).wrapping_add(0x4u32); cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x11007215; continue;
 }
 0x11007209 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)).wrapping_add(0x4u32); cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x11007215; continue;
 }
 0x11007215 => {
  { cpu.sub8(cpu.r8(0xffffffe7u32.wrapping_add(cpu.ebp)), 0x6eu8); }
  if cpu.zf { cpu.poll(); pc = 0x11006faa; continue; }
  pc = 0x1100721f; continue;
 }
 0x1100721f => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x11006faa; continue;
 }
 0x11007227 => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x8u32; cpu.push(v); }
  { let v = 0x10u32; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11007244); f_1100752c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1100751f; continue; }
  pc = 0x11007251; continue;
 }
 0x11007251 => {
  { cpu.and8(cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if !cpu.zf { cpu.poll(); pc = 0x11006faa; continue; }
  pc = 0x1100725b; continue;
 }
 0x1100725b => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)).wrapping_add(0x4u32); cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x11006faa; continue;
 }
 0x1100726f => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.edi & 0x7fffu32; cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0xffffffd4u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11007293); f_11013ff4(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0x1cu32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if (cpu.sf != cpu.of) { pc = 0x11007508; continue; }
  pc = 0x110072a0; continue;
 }
 0x110072a0 => {
  { cpu.sub32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x1100751f; continue; }
  pc = 0x110072aa; continue;
 }
 0x110072aa => {
  { cpu.and8(cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if !cpu.zf { cpu.poll(); pc = 0x11006faa; continue; }
  pc = 0x110072b4; continue;
 }
 0x110072b4 => {
  { let v: u32 = cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)) as i8 as i32 as u32; cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)).wrapping_add(0x4u32); cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0xffffffd4u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110072cd); f_11013ffa(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x11006faa; continue;
 }
 0x110072d8 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(0x110072e2); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub8((cpu.eax as u8), 0xffu8); }
  if cpu.zf { pc = 0x11007508; continue; }
  pc = 0x110072ed; continue;
 }
 0x110072ed => {
  { cpu.and8((cpu.ebx as u8), 0x80u8); }
  if !cpu.zf { pc = 0x110072fe; continue; }
  pc = 0x110072f2; continue;
 }
 0x110072f2 => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.edx = v; }
  { cpu.sub8(cpu.r8(0x110262d0u32.wrapping_add(cpu.edx)), 0x1u8); }
  if cpu.zf { cpu.poll(); pc = 0x110072d8; continue; }
  pc = 0x110072fe; continue;
 }
 0x110072fe => {
  { cpu.and8(cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if !cpu.zf { pc = 0x11007314; continue; }
  pc = 0x11007304; continue;
 }
 0x11007304 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)).wrapping_add(0x4u32); cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11007314; continue;
 }
 0x11007314 => {
  { cpu.sub32(cpu.edi, 0xffffffffu32); }
  if !cpu.zf { pc = 0x1100731e; continue; }
  pc = 0x11007319; continue;
 }
 0x11007319 => {
  { let v: u32 = 0x7fffu32; cpu.edi = v; }
  pc = 0x1100731e; continue;
 }
 0x1100731e => {
  { cpu.and8(cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if !cpu.zf { pc = 0x1100732c; continue; }
  pc = 0x11007324; continue;
 }
 0x11007324 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1100732c; continue;
 }
 0x1100732c => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(0x11007336); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub8((cpu.ebx as u8), 0xffu8); }
  if cpu.zf { pc = 0x11007358; continue; }
  pc = 0x1100733e; continue;
 }
 0x1100733e => {
  { cpu.and8((cpu.ebx as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x11007358; continue; }
  pc = 0x11007342; continue;
 }
 0x11007342 => {
  { cpu.and8((cpu.ebx as u8), 0x80u8); }
  if !cpu.zf { pc = 0x11007353; continue; }
  pc = 0x11007347; continue;
 }
 0x11007347 => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { cpu.sub8(cpu.r8(0x110262d0u32.wrapping_add(cpu.eax)), 0x1u8); }
  if cpu.zf { pc = 0x11007358; continue; }
  pc = 0x11007353; continue;
 }
 0x11007353 => {
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (!cpu.zf && cpu.sf == cpu.of) { cpu.poll(); pc = 0x1100731e; continue; }
  pc = 0x11007358; continue;
 }
 0x11007358 => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(0x11007363); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and8(cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if !cpu.zf { cpu.poll(); pc = 0x11006faa; continue; }
  pc = 0x11007373; continue;
 }
 0x11007373 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  cpu.poll(); pc = 0x11006faa; continue;
 }
 0x1100737e => {
  { cpu.and8(cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if !cpu.zf { pc = 0x11007391; continue; }
  pc = 0x11007384; continue;
 }
 0x11007384 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)).wrapping_add(0x4u32); cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.edx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11007391; continue;
 }
 0x11007391 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.sf == cpu.of) { pc = 0x1100739a; continue; }
  pc = 0x11007395; continue;
 }
 0x11007395 => {
  { let v: u32 = 0x1u32; cpu.edi = v; }
  pc = 0x1100739a; continue;
 }
 0x1100739a => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x110073c6; continue; }
  pc = 0x1100739e; continue;
 }
 0x1100739e => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(0x110073a8); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub8((cpu.eax as u8), 0xffu8); }
  if cpu.zf { pc = 0x11007508; continue; }
  pc = 0x110073b3; continue;
 }
 0x110073b3 => {
  { cpu.and8(cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if !cpu.zf { pc = 0x110073c1; continue; }
  pc = 0x110073b9; continue;
 }
 0x110073b9 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110073c1; continue;
 }
 0x110073c1 => {
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if (!cpu.zf && cpu.sf == cpu.of) { cpu.poll(); pc = 0x1100739e; continue; }
  pc = 0x110073c6; continue;
 }
 0x110073c6 => {
  { cpu.and8(cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if !cpu.zf { cpu.poll(); pc = 0x11006faa; continue; }
  pc = 0x110073d0; continue;
 }
 0x110073d0 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x11006faa; continue;
 }
 0x110073d8 => {
  { let v = 0x20u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v: u32 = 0xffffffb0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110073e5); f_11002b9c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub8((cpu.ebx as u8), 0x5eu8); }
  if !cpu.zf { pc = 0x110073ff; continue; }
  pc = 0x110073f5; continue;
 }
 0x110073f5 => {
  { let v: u32 = 0x1u32; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x110073ff; continue;
 }
 0x110073ff => {
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0xffffffe7u32.wrapping_add(cpu.ebp), v); }
  { cpu.and8((cpu.ebx as u8), (cpu.ebx as u8)); }
  if cpu.zf { pc = 0x1100751f; continue; }
  pc = 0x1100740a; continue;
 }
 0x1100740a => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x7u32; cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.shl8((cpu.edx as u8), (cpu.ecx & 0xff)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.sar32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0xffffffb0u32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(1))) | (cpu.edx as u8); cpu.w8(0xffffffb0u32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { cpu.sub8((cpu.ebx as u8), 0x5du8); }
  if cpu.zf { pc = 0x11007461; continue; }
  pc = 0x11007428; continue;
 }
 0x11007428 => {
  { cpu.sub8((cpu.ebx as u8), 0x2du8); }
  if !cpu.zf { cpu.poll(); pc = 0x110073ff; continue; }
  pc = 0x1100742d; continue;
 }
 0x1100742d => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.eax as u8), cpu.r8(0xffffffe7u32.wrapping_add(cpu.ebp))); }
  if (cpu.zf || cpu.sf != cpu.of) { cpu.poll(); pc = 0x110073ff; continue; }
  pc = 0x11007434; continue;
 }
 0x11007434 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.esi)), 0x5du8); }
  if cpu.zf { cpu.poll(); pc = 0x110073ff; continue; }
  pc = 0x11007439; continue;
 }
 0x11007439 => {
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x11007455; continue;
 }
 0x1100743e => {
  { let v: u32 = cpu.r8(0xffffffe7u32.wrapping_add(cpu.ebp)) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0x7u32; cpu.ecx = v; }
  { let v: u8 = 0x1u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.shl8((cpu.edx as u8), (cpu.ecx & 0xff)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.sar32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u8 = cpu.r8(0xffffffb0u32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(1))) | (cpu.edx as u8); cpu.w8(0xffffffb0u32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(1)), v); }
  pc = 0x11007455; continue;
 }
 0x11007455 => {
  { let v: u8 = cpu.inc8(cpu.r8(0xffffffe7u32.wrapping_add(cpu.ebp))); cpu.w8(0xffffffe7u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0xffffffe7u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.sub8((cpu.ebx as u8), (cpu.eax as u8)); }
  if (!cpu.zf && cpu.sf == cpu.of) { cpu.poll(); pc = 0x1100743e; continue; }
  pc = 0x1100745f; continue;
 }
 0x1100745f => {
  cpu.poll(); pc = 0x110073ff; continue;
 }
 0x11007461 => {
  { cpu.sub32(cpu.edi, 0xffffffffu32); }
  if !cpu.zf { pc = 0x1100746b; continue; }
  pc = 0x11007466; continue;
 }
 0x11007466 => {
  { let v: u32 = 0x7fffu32; cpu.edi = v; }
  pc = 0x1100746b; continue;
 }
 0x1100746b => {
  { cpu.and8(cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if !cpu.zf { pc = 0x1100747e; continue; }
  pc = 0x11007471; continue;
 }
 0x11007471 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)).wrapping_add(0x4u32); cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1100747e; continue;
 }
 0x1100747e => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110074ce; continue;
 }
 0x11007485 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(0x1100748f); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub8((cpu.eax as u8), 0xffu8); }
  if cpu.zf { pc = 0x110074d1; continue; }
  pc = 0x11007496; continue;
 }
 0x11007496 => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 3u32); cpu.eax = v; }
  { let v: u32 = cpu.ecx & 0x7u32; cpu.ecx = v; }
  { let v: u32 = cpu.eax & 0x1fu32; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.edx, (cpu.ecx & 0xff)); cpu.edx = v; }
  { let v: u32 = cpu.r8(0xffffffb0u32.wrapping_add(cpu.ebp).wrapping_add(cpu.eax.wrapping_mul(1))) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.and32(cpu.edx, cpu.eax); cpu.edx = v; }
  { let v: u8 = (!cpu.zf) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edx & 0x1u32; cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp))); }
  if cpu.zf { pc = 0x110074d1; continue; }
  pc = 0x110074bd; continue;
 }
 0x110074bd => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  { cpu.and8(cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if !cpu.zf { pc = 0x110074ce; continue; }
  pc = 0x110074c6; continue;
 }
 0x110074c6 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110074ce; continue;
 }
 0x110074ce => {
  { let v: u32 = cpu.dec32(cpu.edi); cpu.edi = v; }
  if !cpu.sf { cpu.poll(); pc = 0x11007485; continue; }
  pc = 0x110074d1; continue;
 }
 0x110074d1 => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if (cpu.sf != cpu.of) { pc = 0x110074e6; continue; }
  pc = 0x110074d5; continue;
 }
 0x110074d5 => {
  { let v: u32 = (cpu.ebx as u8) as i8 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(0x110074e0); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110074e6; continue;
 }
 0x110074e6 => {
  { cpu.sub32(cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x110074fe; continue; }
  pc = 0x110074ec; continue;
 }
 0x110074ec => {
  { cpu.and8(cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)), 0x1u8); }
  if !cpu.zf { pc = 0x110074fe; continue; }
  pc = 0x110074f2; continue;
 }
 0x110074f2 => {
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110074fe; continue;
 }
 0x110074fe => {
  { cpu.sub8((cpu.ebx as u8), 0xffu8); }
  if cpu.zf { pc = 0x11007508; continue; }
  pc = 0x11007503; continue;
 }
 0x11007503 => {
  cpu.poll(); pc = 0x11006faa; continue;
 }
 0x11007508 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0xffffffffu32; cpu.push(v); }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(0x11007511); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x1100751f; continue; }
  pc = 0x1100751a; continue;
 }
 0x1100751a => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x11007522; continue;
 }
 0x1100751f => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  pc = 0x11007522; continue;
 }
 0x11007522 => {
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
pub fn f_1100752c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100752c); }
 let mut pc: u32 = 0x1100752c;
 loop { match pc {
 0x1100752c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffe8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u8 = 0x0u8; cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x1u32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x11007554; continue;
 }
 0x11007554 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(0x1100755e); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if !cpu.zf { pc = 0x1100757f; continue; }
  pc = 0x11007565; continue;
 }
 0x11007565 => {
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if (cpu.sf != cpu.of) { pc = 0x1100757a; continue; }
  pc = 0x11007569; continue;
 }
 0x11007569 => {
  { cpu.sub32(cpu.ebx, 0x80u32); }
  if (cpu.sf == cpu.of) { pc = 0x1100757a; continue; }
  pc = 0x11007571; continue;
 }
 0x11007571 => {
  { cpu.and8(cpu.r8(0x11027975u32.wrapping_add(cpu.ebx)), 0x1u8); }
  if !cpu.zf { cpu.poll(); pc = 0x11007554; continue; }
  pc = 0x1100757a; continue;
 }
 0x1100757a => {
  { let v: u32 = 0x1u32; cpu.edi = v; }
  pc = 0x1100757f; continue;
 }
 0x1100757f => {
  { let v: u32 = cpu.dec32(cpu.r32(0x18u32.wrapping_add(cpu.ebp))); cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  if cpu.sf { pc = 0x1100769b; continue; }
  pc = 0x11007588; continue;
 }
 0x11007588 => {
  { cpu.sub32(cpu.edi, 0x1u32); }
  if !cpu.zf { pc = 0x110075aa; continue; }
  pc = 0x1100758d; continue;
 }
 0x1100758d => {
  { let v: u32 = 0x2u32; cpu.edi = v; }
  { cpu.sub32(cpu.ebx, 0x2bu32); }
  if cpu.zf { pc = 0x1100759c; continue; }
  pc = 0x11007597; continue;
 }
 0x11007597 => {
  { cpu.sub32(cpu.ebx, 0x2du32); }
  if !cpu.zf { pc = 0x110075aa; continue; }
  pc = 0x1100759c; continue;
 }
 0x1100759c => {
  { cpu.sub32(cpu.ebx, 0x2du32); }
  { let v: u8 = (cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax & 0x1u32; cpu.eax = v; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xffffffffu32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x11007554; continue;
 }
 0x110075aa => {
  { cpu.sub32(cpu.edi, 0x2u32); }
  if !cpu.zf { pc = 0x11007619; continue; }
  pc = 0x110075af; continue;
 }
 0x110075af => {
  { let v: u32 = 0x3u32; cpu.edi = v; }
  { cpu.sub32(cpu.ebx, 0x30u32); }
  if !cpu.zf { pc = 0x110075fc; continue; }
  pc = 0x110075b9; continue;
 }
 0x110075b9 => {
  { let v: u32 = 0x1u32; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110075c9; continue; }
  pc = 0x110075c4; continue;
 }
 0x110075c4 => {
  { cpu.sub32(cpu.esi, 0x10u32); }
  if !cpu.zf { pc = 0x110075fc; continue; }
  pc = 0x110075c9; continue;
 }
 0x110075c9 => {
  { let v: u32 = cpu.inc32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  let t = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.push(0x110075d3); cpu.call(t);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0x18u32.wrapping_add(cpu.ebp))); cpu.w32(0x18u32.wrapping_add(cpu.ebp), v); }
  if cpu.sf { pc = 0x1100769b; continue; }
  pc = 0x110075df; continue;
 }
 0x110075df => {
  { cpu.sub32(cpu.ebx, 0x78u32); }
  if cpu.zf { pc = 0x110075e9; continue; }
  pc = 0x110075e4; continue;
 }
 0x110075e4 => {
  { cpu.sub32(cpu.ebx, 0x58u32); }
  if !cpu.zf { pc = 0x110075f3; continue; }
  pc = 0x110075e9; continue;
 }
 0x110075e9 => {
  { let v: u32 = 0x10u32; cpu.esi = v; }
  cpu.poll(); pc = 0x11007554; continue;
 }
 0x110075f3 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x110075fc; continue; }
  pc = 0x110075f7; continue;
 }
 0x110075f7 => {
  { let v: u32 = 0x8u32; cpu.esi = v; }
  pc = 0x110075fc; continue;
 }
 0x110075fc => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x11007607; continue; }
  pc = 0x11007600; continue;
 }
 0x11007600 => {
  { let v: u32 = 0xau32; cpu.esi = v; }
  pc = 0x11007619; continue;
 }
 0x11007607 => {
  { cpu.sub32(cpu.esi, 0x1u32); }
  if (cpu.sf != cpu.of) { pc = 0x1100769b; continue; }
  pc = 0x11007610; continue;
 }
 0x11007610 => {
  { cpu.sub32(cpu.esi, 0x24u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1100769b; continue; }
  pc = 0x11007619; continue;
 }
 0x11007619 => {
  { cpu.sub32(cpu.edi, 0x3u32); }
  if !cpu.zf { cpu.poll(); pc = 0x11007554; continue; }
  pc = 0x11007622; continue;
 }
 0x11007622 => {
  { cpu.sub32(cpu.ebx, 0x30u32); }
  if (cpu.sf != cpu.of) { pc = 0x11007634; continue; }
  pc = 0x11007627; continue;
 }
 0x11007627 => {
  { cpu.sub32(cpu.ebx, 0x39u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11007634; continue; }
  pc = 0x1100762c; continue;
 }
 0x1100762c => {
  { let v: u32 = 0xffffffd0u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11007656; continue;
 }
 0x11007634 => {
  { cpu.sub32(cpu.ebx, 0x61u32); }
  if (cpu.sf != cpu.of) { pc = 0x11007646; continue; }
  pc = 0x11007639; continue;
 }
 0x11007639 => {
  { cpu.sub32(cpu.ebx, 0x7au32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11007646; continue; }
  pc = 0x1100763e; continue;
 }
 0x1100763e => {
  { let v: u32 = 0xffffffa9u32.wrapping_add(cpu.ebx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11007656; continue;
 }
 0x11007646 => {
  { cpu.sub32(cpu.ebx, 0x41u32); }
  if (cpu.sf != cpu.of) { pc = 0x1100769b; continue; }
  pc = 0x1100764b; continue;
 }
 0x1100764b => {
  { cpu.sub32(cpu.ebx, 0x5au32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x1100769b; continue; }
  pc = 0x11007650; continue;
 }
 0x11007650 => {
  { let v: u32 = 0xffffffc9u32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x11007656; continue;
 }
 0x11007656 => {
  { cpu.sub32(cpu.esi, cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp))); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x1100769b; continue; }
  pc = 0x1100765b; continue;
 }
 0x1100765b => {
  { let v: u32 = cpu.inc32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp))); cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.esi; cpu.imul32(v); }
  { let v: u32 = cpu.eax.wrapping_add(cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp))); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v = cpu.esi; cpu.div32(v); }
  { cpu.sub32(cpu.ecx, cpu.eax); }
  if cpu.zf { cpu.poll(); pc = 0x11007554; continue; }
  pc = 0x1100767e; continue;
 }
 0x1100767e => {
  { let v: u32 = 0x2u32; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub8(cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)), 0x0u8); }
  { let v: u32 = 0x80000000u32; cpu.ecx = v; }
  if !cpu.zf { pc = 0x11007691; continue; }
  pc = 0x11007690; continue;
 }
 0x11007690 => {
  { let v: u32 = cpu.dec32(cpu.ecx); cpu.ecx = v; }
  pc = 0x11007691; continue;
 }
 0x11007691 => {
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x1100769b; continue;
 }
 0x1100769b => {
  { cpu.sub32(cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)), 0x2u32); }
  if cpu.zf { pc = 0x110076b8; continue; }
  pc = 0x110076a1; continue;
 }
 0x110076a1 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  let t = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.push(0x110076a9); cpu.call(t);
  { let v: u32 = cpu.esp.wrapping_add(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.dec32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub8(cpu.r8(0xffffffffu32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x110076b8; continue; }
  pc = 0x110076b5; continue;
 }
 0x110076b5 => {
  { let v: u32 = cpu.neg32(cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp))); cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110076b8; continue;
 }
 0x110076b8 => {
  { cpu.sub32(cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if !cpu.zf { pc = 0x110076c8; continue; }
  pc = 0x110076be; continue;
 }
 0x110076be => {
  { let v: u32 = cpu.edx | 0xffffffffu32; cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  if cpu.zf { pc = 0x110076c5; continue; }
  pc = 0x110076c4; continue;
 }
 0x110076c4 => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  pc = 0x110076c5; continue;
 }
 0x110076c5 => {
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x110076c8; continue;
 }
 0x110076c8 => {
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.edx)), cpu.ecx); cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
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
pub fn f_110076e4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110076e4); }
 let mut pc: u32 = 0x110076e4;
 loop { match pc {
 0x110076e4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = 0x200u32; cpu.push(v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x110076f8; continue; }
  pc = 0x110076f5; continue;
 }
 0x110076f5 => {
  { let v: u32 = cpu.edx.wrapping_add(0x2u32); cpu.edx = v; }
  pc = 0x110076f8; continue;
 }
 0x110076f8 => {
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11007703); f_11007790(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11007708(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11007708); }
 let mut pc: u32 = 0x11007708;
 loop { match pc {
 0x11007708 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r16(0x0u32.wrapping_add(cpu.ebx)) as i16 as i32 as u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r16(0x2u32.wrapping_add(cpu.ebx)) as i16 as i32 as u32; cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x11007721); f_110094b0(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x1100772c; continue; }
  pc = 0x11007728; continue;
 }
 0x11007728 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  pc = 0x1100772f; continue;
 }
 0x1100772c => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x1100772f; continue;
 }
 0x1100772f => {
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11007734(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11007734); }
 let mut pc: u32 = 0x11007734;
 loop { match pc {
 0x11007734 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.r32(0x11025d6cu32)); }
  if cpu.cf { pc = 0x11007751; continue; }
  pc = 0x11007746; continue;
 }
 0x11007746 => {
  { let v = 0xfffffffau32; cpu.push(v); }
  cpu.push(0x1100774d); f_11009bac(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11007751 => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx & 0xc000u32; cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if !cpu.zf { pc = 0x11007785; continue; }
  pc = 0x1100775d; continue;
 }
 0x1100775d => {
  { cpu.sub32(cpu.edx, 0xc000u32); }
  if cpu.zf { pc = 0x11007785; continue; }
  pc = 0x11007765; continue;
 }
 0x11007765 => {
  { let v: u32 = cpu.r32(0x11025d70u32.wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx & 0xffff3fffu32; cpu.ebx = v; }
  { let v: u32 = cpu.edx | cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.and32(cpu.eax, 0xc000u32); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x11025d70u32.wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x11007785 => {
  { let v = 0xffffffedu32; cpu.push(v); }
  cpu.push(0x1100778c); f_11009bac(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11007790(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11007790); }
 let mut pc: u32 = 0x11007790;
 loop { match pc {
 0x11007790 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u16 = cpu.r16(0x14u32.wrapping_add(cpu.ebx)); cpu.eax = (cpu.eax & 0xffff0000) | v as u32; }
  { cpu.sub16((cpu.eax as u16), (cpu.ebx as u16)); }
  if !cpu.zf { pc = 0x110077b5; continue; }
  pc = 0x110077a8; continue;
 }
 0x110077a8 => {
  { cpu.sub32(cpu.esi, 0x2u32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x110077b5; continue; }
  pc = 0x110077ad; continue;
 }
 0x110077ad => {
  { cpu.sub32(cpu.edi, 0x7fffffffu32); }
  if (cpu.cf || cpu.zf) { pc = 0x110077ba; continue; }
  pc = 0x110077b5; continue;
 }
 0x110077b5 => {
  { let v: u32 = cpu.or32(cpu.eax, 0xffffffffu32); cpu.eax = v; }
  pc = 0x110077dc; continue;
 }
 0x110077ba => {
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.ebx)), 0x0u32); }
  if cpu.zf { pc = 0x110077cd; continue; }
  pc = 0x110077c0; continue;
 }
 0x110077c0 => {
  { let v = 0x1u32; cpu.push(v); }
  { let v = 0x0u32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110077ca); f_110066dc(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  pc = 0x110077cd; continue;
 }
 0x110077cd => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x110077d9); f_11005c8c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  pc = 0x110077dc; continue;
 }
 0x110077dc => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110077e4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110077e4); }
 let mut pc: u32 = 0x110077e4;
 loop { match pc {
 0x110077e4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.and8(((cpu.eax >> 8) as u8), 0x1u8); }
  if cpu.zf { pc = 0x1100780d; continue; }
  pc = 0x110077f2; continue;
 }
 0x110077f2 => {
  { let v: u32 = 0x14u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(0x4u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.eax | cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11007806); f_1100a7ec(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x1100780d => {
  { let v: u32 = cpu.eax | cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11007817); f_1100a7ec(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_1100781c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x1100781c); }
 let mut pc: u32 = 0x1100781c;
 loop { match pc {
 0x1100781c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x1100786e; continue; }
  pc = 0x1100782f; continue;
 }
 0x1100782f => {
  { let v = cpu.esi; cpu.push(v); }
  cpu.push(0x11007835); f_11002f40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { cpu.sub32(cpu.edi, cpu.eax); }
  if (!cpu.cf && !cpu.zf) { pc = 0x1100784b; continue; }
  pc = 0x1100783a; continue;
 }
 0x1100783a => {
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11007842); f_11003200(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edi.wrapping_mul(1)), v); }
  pc = 0x1100786e; continue;
 }
 0x1100784b => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.ecx | 0xffffffffu32; cpu.ecx = v; }
  { cpu.scas(1, 2); }
  { let v: u32 = !cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  { let a = cpu.edi; let b = cpu.esi; { let v: u32 = b; cpu.edi = v; } { let v: u32 = a; cpu.esi = v; } }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  { cpu.movs(1, true); }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  pc = 0x1100786e; continue;
 }
 0x1100786e => {
  { let v: u32 = cpu.pop(); cpu.edi = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11007874(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11007874); }
 let mut pc: u32 = 0x11007874;
 loop { match pc {
 0x11007874 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.sub8(cpu.r8(0xffffffffu32.wrapping_add(cpu.eax)), 0x2eu8); }
  if !cpu.zf { pc = 0x11007881; continue; }
  pc = 0x11007880; continue;
 }
 0x11007880 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  pc = 0x11007881; continue;
 }
 0x11007881 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax)); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.sub8((cpu.edx as u8), 0x1u8); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  if cpu.cf { pc = 0x110078a0; continue; }
  pc = 0x11007889; continue;
 }
 0x11007889 => {
  { let v: u8 = cpu.sub8((cpu.edx as u8), 0x2eu8); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x110078a0; continue; }
  pc = 0x1100788e; continue;
 }
 0x1100788e => {
  { let v: u8 = cpu.sub8((cpu.edx as u8), 0xbu8); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x1100789a; continue; }
  pc = 0x11007893; continue;
 }
 0x11007893 => {
  { let v: u8 = cpu.sub8((cpu.edx as u8), 0x22u8); cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  if cpu.zf { pc = 0x110078a0; continue; }
  pc = 0x11007898; continue;
 }
 0x11007898 => {
  pc = 0x110078a7; continue;
 }
 0x1100789a => {
  { cpu.sub8(cpu.r8(0xfffffffeu32.wrapping_add(cpu.eax)), 0x0u8); }
  if !cpu.zf { pc = 0x110078a7; continue; }
  pc = 0x110078a0; continue;
 }
 0x110078a0 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x110078a7 => {
  { let v: u32 = cpu.xor32(cpu.eax, cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_110078ac(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x110078ac); }
 let mut pc: u32 = 0x110078ac;
 loop { match pc {
 0x110078ac => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffef8u32); cpu.esp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { cpu.sub32(cpu.r32(0xcu32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x110078c6; continue; }
  pc = 0x110078c0; continue;
 }
 0x110078c0 => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x110078c6; continue;
 }
 0x110078c6 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x110078d2; continue; }
  pc = 0x110078cc; continue;
 }
 0x110078cc => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x110078d2; continue;
 }
 0x110078d2 => {
  { cpu.sub32(cpu.r32(0x14u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x110078de; continue; }
  pc = 0x110078d8; continue;
 }
 0x110078d8 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  pc = 0x110078de; continue;
 }
 0x110078de => {
  { cpu.sub32(cpu.r32(0x18u32.wrapping_add(cpu.ebp)), 0x0u32); }
  if cpu.zf { pc = 0x110078ea; continue; }
  pc = 0x110078e4; continue;
 }
 0x110078e4 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  pc = 0x110078ea; continue;
 }
 0x110078ea => {
  { let v: u32 = 0xfffffef8u32.wrapping_add(cpu.ebp); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110078f9); f_11002f40(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.eax, 0x104u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x11007908; continue; }
  pc = 0x11007903; continue;
 }
 0x11007903 => {
  { let v: u32 = 0x104u32; cpu.esi = v; }
  pc = 0x11007908; continue;
 }
 0x11007908 => {
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x11007917); f_11003200(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.esi); cpu.ebx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x11007921; continue;
 }
 0x11007921 => {
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.ebx)) as i8 as i32 as u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x2fu32); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x11007945; continue; }
  pc = 0x1100792a; continue;
 }
 0x1100792a => {
  if cpu.zf { pc = 0x110079c2; continue; }
  pc = 0x11007930; continue;
 }
 0x11007930 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x1u32); cpu.eax = v; }
  if cpu.cf { pc = 0x1100799d; continue; }
  pc = 0x11007935; continue;
 }
 0x11007935 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x29u32); cpu.eax = v; }
  if cpu.zf { pc = 0x11007a07; continue; }
  pc = 0x1100793e; continue;
 }
 0x1100793e => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x4u32); cpu.eax = v; }
  if cpu.zf { pc = 0x1100795a; continue; }
  pc = 0x11007943; continue;
 }
 0x11007943 => {
  cpu.poll(); pc = 0x11007921; continue;
 }
 0x11007945 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x3au32); cpu.eax = v; }
  if cpu.zf { pc = 0x11007993; continue; }
  pc = 0x1100794a; continue;
 }
 0x1100794a => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x5u32); cpu.eax = v; }
  if cpu.zf { pc = 0x11007a07; continue; }
  pc = 0x11007953; continue;
 }
 0x11007953 => {
  { let v: u32 = cpu.sub32(cpu.eax, 0x1du32); cpu.eax = v; }
  if cpu.zf { pc = 0x110079c2; continue; }
  pc = 0x11007958; continue;
 }
 0x11007958 => {
  cpu.poll(); pc = 0x11007921; continue;
 }
 0x1100795a => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x1100796d; continue; }
  pc = 0x1100795e; continue;
 }
 0x1100795e => {
  { cpu.sub8(cpu.r8(0x1u32.wrapping_add(cpu.ebx)), 0x0u8); }
  if !cpu.zf { pc = 0x1100796d; continue; }
  pc = 0x11007964; continue;
 }
 0x11007964 => {
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x1100796a); f_11007874(cpu);
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  pc = 0x1100796d; continue;
 }
 0x1100796d => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { cpu.poll(); pc = 0x11007921; continue; }
  pc = 0x11007971; continue;
 }
 0x11007971 => {
  { cpu.and32(cpu.edi, 0x2u32); }
  if !cpu.zf { cpu.poll(); pc = 0x11007921; continue; }
  pc = 0x11007979; continue;
 }
 0x11007979 => {
  { let v = 0xffu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edi | 0x2u32; cpu.edi = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x1100798b); f_1100781c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  cpu.poll(); pc = 0x11007921; continue;
 }
 0x11007993 => {
  { let v: u32 = 0xfffffefau32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { cpu.sub32(cpu.ebx, cpu.edx); }
  if !cpu.zf { cpu.poll(); pc = 0x11007921; continue; }
  pc = 0x1100799d; continue;
 }
 0x1100799d => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x110079c2; continue; }
  pc = 0x110079a1; continue;
 }
 0x110079a1 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ebx)), 0x0u8); }
  if cpu.zf { pc = 0x110079aa; continue; }
  pc = 0x110079a7; continue;
 }
 0x110079a7 => {
  { let v: u32 = cpu.edi | 0x8u32; cpu.edi = v; }
  pc = 0x110079aa; continue;
 }
 0x110079aa => {
  { let v = 0xffu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.push(0x110079b9); f_1100781c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  pc = 0x11007a17; continue;
 }
 0x110079c2 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { cpu.poll(); pc = 0x11007921; continue; }
  pc = 0x110079ca; continue;
 }
 0x110079ca => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ebx)), 0x0u8); }
  if cpu.zf { pc = 0x110079d4; continue; }
  pc = 0x110079d1; continue;
 }
 0x110079d1 => {
  { let v: u32 = cpu.edi | 0x4u32; cpu.edi = v; }
  pc = 0x110079d4; continue;
 }
 0x110079d4 => {
  { let v = 0xffu32; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x110079e3); f_1100781c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ebx)), 0x0u8); }
  if cpu.zf { pc = 0x11007a17; continue; }
  pc = 0x110079ef; continue;
 }
 0x110079ef => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ebx)), 0x3au8); }
  if !cpu.zf { cpu.poll(); pc = 0x11007921; continue; }
  pc = 0x110079f8; continue;
 }
 0x110079f8 => {
  { let v: u32 = 0xfffffefau32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { cpu.sub32(cpu.ebx, cpu.edx); }
  if cpu.zf { pc = 0x11007a17; continue; }
  pc = 0x11007a02; continue;
 }
 0x11007a02 => {
  cpu.poll(); pc = 0x11007921; continue;
 }
 0x11007a07 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { cpu.poll(); pc = 0x11007921; continue; }
  pc = 0x11007a0f; continue;
 }
 0x11007a0f => {
  { let v: u32 = cpu.edi | 0x1u32; cpu.edi = v; }
  cpu.poll(); pc = 0x11007921; continue;
 }
 0x11007a17 => {
  { cpu.sub8(cpu.r8(0x0u32.wrapping_add(cpu.ebx)), 0x3au8); }
  if !cpu.zf { pc = 0x11007a3d; continue; }
  pc = 0x11007a1c; continue;
 }
 0x11007a1c => {
  { cpu.sub8(cpu.r8(0xfffffef9u32.wrapping_add(cpu.ebp)), 0x0u8); }
  if cpu.zf { pc = 0x11007a28; continue; }
  pc = 0x11007a25; continue;
 }
 0x11007a25 => {
  { let v: u32 = cpu.edi | 0x10u32; cpu.edi = v; }
  pc = 0x11007a28; continue;
 }
 0x11007a28 => {
  { let v = 0x2u32; cpu.push(v); }
  { let v: u32 = 0xfffffef9u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  cpu.push(0x11007a3a); f_1100781c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0xcu32); cpu.esp = v; }
  pc = 0x11007a3d; continue;
 }
 0x11007a3d => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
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
pub fn f_11007a48(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11007a48); }
 let mut pc: u32 = 0x11007a48;
 loop { match pc {
 0x11007a48 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11007a64); f_110078ac(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x14u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11007a6c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11007a6c); }
 let mut pc: u32 = 0x11007a6c;
 loop { match pc {
 0x11007a6c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  cpu.push(0x11007a84); f_11002b2c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xcu32); cpu.esp = v; }
  { let v: u32 = cpu.add32(cpu.r32(0x0u32.wrapping_add(cpu.esi)), cpu.ebx); cpu.w32(0x0u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11007a94(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11007a94); }
 let mut pc: u32 = 0x11007a94;
 loop { match pc {
 0x11007a94 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = 0x10u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x11007a6cu32; cpu.push(v); }
  cpu.push(0x11007ab3); f_11007f2c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_11007ab8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x11007ab8); }
 let mut pc: u32 = 0x11007ab8;
 loop { match pc {
 0x11007ab8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u8 = 0x0u8; cpu.w8(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v = cpu.eax; cpu.push(v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v = cpu.edx; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v = 0x11007a6cu32; cpu.push(v); }
  cpu.push(0x11007ae6); f_11007f2c(cpu);
  { let v: u32 = cpu.add32(cpu.esp, 0x10u32); cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
