#![allow(warnings)]
use recomp_runtime::Cpu;
use super::*;

pub fn f_00455f88(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455f88); }
 let mut pc: u32 = 0x455f88;
 loop { match pc {
 0x455f88 => {
  { let v: u32 = cpu.esp.wrapping_add(0xffffffe8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = 0xb5u32; cpu.eax = v; }
  cpu.push(0x455fc5); f_00428be8(cpu);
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
pub fn f_00455fd6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x455fd6); }
 let mut pc: u32 = 0x455fd6;
 loop { match pc {
 0x455fd6 => {
  { let v: u32 = cpu.esp.wrapping_add(0xffffffe8u32); cpu.esp = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  cpu.push(0x456007); f_00428be8(cpu);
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
pub fn f_00456018(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456018); }
 let mut pc: u32 = 0x456018;
 loop { match pc {
 0x456018 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x456022); f_00463684(cpu);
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
pub fn f_00456032(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456032); }
 let mut pc: u32 = 0x456032;
 loop { match pc {
 0x456032 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x456039); f_0046347c(cpu);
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
pub fn f_00456049(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456049); }
 let mut pc: u32 = 0x456049;
 loop { match pc {
 0x456049 => {
  { let v: u32 = cpu.esp.wrapping_add(0xffffffecu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  cpu.push(0x45607e); f_00463494(cpu);
  { let v: u32 = 0xfffffff9u32; cpu.eax = v; }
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
pub fn f_0045608f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45608f); }
 let mut pc: u32 = 0x45608f;
 loop { match pc {
 0x45608f => {
  { let v: u32 = cpu.esp.wrapping_add(0xffffffecu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xffffffffu32; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  cpu.push(0x4560c6); f_00463494(cpu);
  { let v: u32 = 0xfffffffau32; cpu.eax = v; }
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
pub fn f_004560d7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4560d7); }
 let mut pc: u32 = 0x4560d7;
 loop { match pc {
 0x4560d7 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x4560de); f_00463438(cpu);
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
pub fn f_004560ef(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4560ef); }
 let mut pc: u32 = 0x4560ef;
 loop { match pc {
 0x4560ef => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x4560f6); f_004633e0(cpu);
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
pub fn f_00456107(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456107); }
 let mut pc: u32 = 0x456107;
 loop { match pc {
 0x456107 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x45610e); f_004633c8(cpu);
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
pub fn f_0045611f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45611f); }
 let mut pc: u32 = 0x45611f;
 loop { match pc {
 0x45611f => {
  cpu.push(0x456124); f_004633b4(cpu);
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
pub fn f_00456132(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456132); }
 let mut pc: u32 = 0x456132;
 loop { match pc {
 0x456132 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  cpu.push(0x456148); f_00463384(cpu);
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
pub fn f_00456159(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456159); }
 let mut pc: u32 = 0x456159;
 loop { match pc {
 0x456159 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x456160); f_0046335c(cpu);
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
pub fn f_00456171(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456171); }
 let mut pc: u32 = 0x456171;
 loop { match pc {
 0x456171 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x456178); f_00463334(cpu);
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
pub fn f_00456189(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456189); }
 let mut pc: u32 = 0x456189;
 loop { match pc {
 0x456189 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  cpu.push(0x456193); f_00463274(cpu);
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
pub fn f_004561a4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4561a4); }
 let mut pc: u32 = 0x4561a4;
 loop { match pc {
 0x4561a4 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  cpu.push(0x4561ba); f_00462dfc(cpu);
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
pub fn f_004561cb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4561cb); }
 let mut pc: u32 = 0x4561cb;
 loop { match pc {
 0x4561cb => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0x1u32); }
  if !cpu.zf { pc = 0x4561e9; continue; }
  pc = 0x4561d0; continue;
 }
 0x4561d0 => {
  { let v: u32 = cpu.r32(0xbcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4561e9; continue; }
  pc = 0x4561da; continue;
 }
 0x4561da => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x4561e7); f_00458b74(cpu);
  pc = 0x4561f3; continue;
 }
 0x4561e9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  cpu.push(0x4561f3); f_00462d84(cpu);
  pc = 0x4561f3; continue;
 }
 0x4561f3 => {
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
pub fn f_00456204(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456204); }
 let mut pc: u32 = 0x456204;
 loop { match pc {
 0x456204 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x45620b); f_00462d6c(cpu);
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
pub fn f_0045621c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45621c); }
 let mut pc: u32 = 0x45621c;
 loop { match pc {
 0x45621c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x456223); f_00462d54(cpu);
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
pub fn f_00456234(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456234); }
 let mut pc: u32 = 0x456234;
 loop { match pc {
 0x456234 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x45623b); f_00462d3c(cpu);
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
pub fn f_0045624c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45624c); }
 let mut pc: u32 = 0x45624c;
 loop { match pc {
 0x45624c => {
  cpu.push(0x456251); f_00462d28(cpu);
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
pub fn f_0045625f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45625f); }
 let mut pc: u32 = 0x45625f;
 loop { match pc {
 0x45625f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x456266); f_00462d10(cpu);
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
pub fn f_00456277(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456277); }
 let mut pc: u32 = 0x456277;
 loop { match pc {
 0x456277 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x45627e); f_00462cf8(cpu);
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
pub fn f_0045628f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45628f); }
 let mut pc: u32 = 0x45628f;
 loop { match pc {
 0x45628f => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0x1u32); }
  if !cpu.zf { pc = 0x4562ad; continue; }
  pc = 0x456294; continue;
 }
 0x456294 => {
  { let v: u32 = cpu.r32(0xbcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4562ad; continue; }
  pc = 0x45629e; continue;
 }
 0x45629e => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x4562ab); f_00458b74(cpu);
  pc = 0x4562b4; continue;
 }
 0x4562ad => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x4562b4); f_00462ce0(cpu);
  pc = 0x4562b4; continue;
 }
 0x4562b4 => {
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
pub fn f_004562c5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4562c5); }
 let mut pc: u32 = 0x4562c5;
 loop { match pc {
 0x4562c5 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x4562cc); f_00462cb0(cpu);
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
pub fn f_004562da(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4562da); }
 let mut pc: u32 = 0x4562da;
 loop { match pc {
 0x4562da => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  cpu.push(0x4562e4); f_00462c94(cpu);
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
pub fn f_004562f5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4562f5); }
 let mut pc: u32 = 0x4562f5;
 loop { match pc {
 0x4562f5 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  cpu.push(0x4562ff); f_00462c78(cpu);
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
pub fn f_00456310(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456310); }
 let mut pc: u32 = 0x456310;
 loop { match pc {
 0x456310 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  cpu.push(0x45631a); f_00462c5c(cpu);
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
pub fn f_0045632b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45632b); }
 let mut pc: u32 = 0x45632b;
 loop { match pc {
 0x45632b => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  cpu.push(0x456335); f_00462c40(cpu);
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
pub fn f_00456346(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456346); }
 let mut pc: u32 = 0x456346;
 loop { match pc {
 0x456346 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  cpu.push(0x45635f); f_00462be4(cpu);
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
pub fn f_00456370(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456370); }
 let mut pc: u32 = 0x456370;
 loop { match pc {
 0x456370 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x456377); f_00462ad0(cpu);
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
pub fn f_00456388(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456388); }
 let mut pc: u32 = 0x456388;
 loop { match pc {
 0x456388 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff0u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  cpu.push(0x4563b3); f_00462a8c(cpu);
  { let v: u32 = 0xfffffff9u32; cpu.eax = v; }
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
pub fn f_004563c4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4563c4); }
 let mut pc: u32 = 0x4563c4;
 loop { match pc {
 0x4563c4 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  cpu.push(0x4563ce); f_00462a70(cpu);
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
pub fn f_004563df(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4563df); }
 let mut pc: u32 = 0x4563df;
 loop { match pc {
 0x4563df => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  cpu.push(0x4563ec); f_00462a64(cpu);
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
pub fn f_004563fd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4563fd); }
 let mut pc: u32 = 0x4563fd;
 loop { match pc {
 0x4563fd => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.edx, 0x1u32); }
  if !cpu.zf { pc = 0x456428; continue; }
  pc = 0x45640a; continue;
 }
 0x45640a => {
  { let v: u32 = cpu.r32(0xbcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x456428; continue; }
  pc = 0x456414; continue;
 }
 0x456414 => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x456421); f_00458b74(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x456446; continue;
 }
 0x456428 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x456441); f_004629ac(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x456446; continue;
 }
 0x456446 => {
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
pub fn f_00456457(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456457); }
 let mut pc: u32 = 0x456457;
 loop { match pc {
 0x456457 => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.edx, 0x1u32); }
  if !cpu.zf { pc = 0x456482; continue; }
  pc = 0x456464; continue;
 }
 0x456464 => {
  { let v: u32 = cpu.r32(0xbcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x456482; continue; }
  pc = 0x45646e; continue;
 }
 0x45646e => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x45647b); f_00458b74(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x456497; continue;
 }
 0x456482 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x456492); f_0046297c(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x456497; continue;
 }
 0x456497 => {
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
pub fn f_004564a8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4564a8); }
 let mut pc: u32 = 0x4564a8;
 loop { match pc {
 0x4564a8 => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.edx, 0x1u32); }
  if !cpu.zf { pc = 0x4564d3; continue; }
  pc = 0x4564b5; continue;
 }
 0x4564b5 => {
  { let v: u32 = cpu.r32(0xbcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4564d3; continue; }
  pc = 0x4564bf; continue;
 }
 0x4564bf => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x4564cc); f_00458b74(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x4564e8; continue;
 }
 0x4564d3 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x4564e3); f_0046294c(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x4564e8; continue;
 }
 0x4564e8 => {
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
pub fn f_004564f9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4564f9); }
 let mut pc: u32 = 0x4564f9;
 loop { match pc {
 0x4564f9 => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.edx, 0x1u32); }
  if !cpu.zf { pc = 0x456524; continue; }
  pc = 0x456506; continue;
 }
 0x456506 => {
  { let v: u32 = cpu.r32(0xbcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x456524; continue; }
  pc = 0x456510; continue;
 }
 0x456510 => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x45651d); f_00458b74(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x456539; continue;
 }
 0x456524 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x456534); f_0046291c(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x456539; continue;
 }
 0x456539 => {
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
pub fn f_0045654a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45654a); }
 let mut pc: u32 = 0x45654a;
 loop { match pc {
 0x45654a => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.edx, 0x1u32); }
  if !cpu.zf { pc = 0x456575; continue; }
  pc = 0x456557; continue;
 }
 0x456557 => {
  { let v: u32 = cpu.r32(0xbcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x456575; continue; }
  pc = 0x456561; continue;
 }
 0x456561 => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x45656e); f_00458b74(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x456593; continue;
 }
 0x456575 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x45658e); f_00462890(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x456593; continue;
 }
 0x456593 => {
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
pub fn f_004565a4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4565a4); }
 let mut pc: u32 = 0x4565a4;
 loop { match pc {
 0x4565a4 => {
  pc = 0x4565d6; continue;
 }
 0x4565d6 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff0u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  cpu.push(0x456601); f_0046284c(cpu);
  { let v: u32 = 0xfffffff9u32; cpu.eax = v; }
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
pub fn f_004565a6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4565a6); }
 let mut pc: u32 = 0x4565a6;
 loop { match pc {
 0x4565a6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.and32(cpu.edx, 0x60u32); cpu.edx = v; }
  if cpu.zf { pc = 0x457840; continue; }
  pc = 0x4565b3; continue;
 }
 0x4565b3 => {
  { let v: u32 = 0xffffffe0u32; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.edx); cpu.eax = v; }
  if cpu.zf { pc = 0x457806; continue; }
  pc = 0x4565c0; continue;
 }
 0x4565c0 => {
  { let v: u32 = 0xffffffc0u32; cpu.eax = v; }
  { let v: u32 = cpu.add32(cpu.eax, cpu.edx); cpu.eax = v; }
  if cpu.zf { pc = 0x4577ca; continue; }
  pc = 0x4565cd; continue;
 }
 0x4565cd => {
  { let v: u32 = cpu.add32(cpu.edx, 0xffffffa0u32); cpu.edx = v; }
  if cpu.zf { pc = 0x45778c; continue; }
  pc = 0x4565d6; continue;
 }
 0x4565d6 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff0u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  cpu.push(0x456601); f_0046284c(cpu);
  { let v: u32 = 0xfffffff9u32; cpu.eax = v; }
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
 0x45778c => {
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebx); cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edi)); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  cpu.push(0x4577b9); f_0046270c(cpu);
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
 0x4577ca => {
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebx); cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  cpu.push(0x4577f5); f_0046270c(cpu);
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
 0x457806 => {
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebx); cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff4u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  cpu.push(0x45782f); f_0046270c(cpu);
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
 0x457840 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff4u32); cpu.esp = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  cpu.push(0x45785f); f_0046270c(cpu);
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
pub fn f_00456612(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456612); }
 let mut pc: u32 = 0x456612;
 loop { match pc {
 0x456612 => {
  { let v: u32 = 0x8au32; cpu.eax = v; }
  cpu.push(0x45661c); f_00460fc0(cpu);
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
pub fn f_0045662c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45662c); }
 let mut pc: u32 = 0x45662c;
 loop { match pc {
 0x45662c => {
  { let v: u32 = 0x89u32; cpu.eax = v; }
  cpu.push(0x456636); f_00460fc0(cpu);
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
pub fn f_00456646(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456646); }
 let mut pc: u32 = 0x456646;
 loop { match pc {
 0x456646 => {
  { let v: u32 = cpu.esp.wrapping_add(0xffffffe8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = 0x88u32; cpu.eax = v; }
  cpu.push(0x456683); f_00428be8(cpu);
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
pub fn f_00456694(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456694); }
 let mut pc: u32 = 0x456694;
 loop { match pc {
 0x456694 => {
  { let v: u32 = cpu.esp.wrapping_add(0xffffffe8u32); cpu.esp = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  cpu.push(0x4566c5); f_00428be8(cpu);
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
pub fn f_004566d6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4566d6); }
 let mut pc: u32 = 0x4566d6;
 loop { match pc {
 0x4566d6 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0x1u32); }
  if !cpu.zf { pc = 0x457870; continue; }
  pc = 0x4566df; continue;
 }
 0x4566df => {
  { let v: u32 = 0x2u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x4566e5; continue;
 }
 0x4566e5 => {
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
 0x457870 => {
  cpu.push(0x457875); f_00462648(cpu);
  cpu.poll(); pc = 0x4566e5; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004566f3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4566f3); }
 let mut pc: u32 = 0x4566f3;
 loop { match pc {
 0x4566f3 => {
  cpu.push(0x4566f8); f_00462634(cpu);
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
pub fn f_00456708(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456708); }
 let mut pc: u32 = 0x456708;
 loop { match pc {
 0x456708 => {
  cpu.push(0x45670d); f_0046261c(cpu);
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
pub fn f_0045671b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45671b); }
 let mut pc: u32 = 0x45671b;
 loop { match pc {
 0x45671b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x456722); f_004625d4(cpu);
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
pub fn f_00456733(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456733); }
 let mut pc: u32 = 0x456733;
 loop { match pc {
 0x456733 => {
  cpu.push(0x456738); f_004625bc(cpu);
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
pub fn f_00456746(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456746); }
 let mut pc: u32 = 0x456746;
 loop { match pc {
 0x456746 => {
  cpu.push(0x45674b); f_004625a8(cpu);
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
pub fn f_00456759(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456759); }
 let mut pc: u32 = 0x456759;
 loop { match pc {
 0x456759 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0xfffffff8u32); cpu.ebx = v; }
  cpu.push(0x456769); f_00462584(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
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
pub fn f_0045677c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45677c); }
 let mut pc: u32 = 0x45677c;
 loop { match pc {
 0x45677c => {
  cpu.push(0x456781); f_0046256c(cpu);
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
pub fn f_0045678f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45678f); }
 let mut pc: u32 = 0x45678f;
 loop { match pc {
 0x45678f => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x4567a6); f_00462504(cpu);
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
pub fn f_004567b7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4567b7); }
 let mut pc: u32 = 0x4567b7;
 loop { match pc {
 0x4567b7 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x4567d0); f_00461eec(cpu);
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
pub fn f_004567e1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4567e1); }
 let mut pc: u32 = 0x4567e1;
 loop { match pc {
 0x4567e1 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x4567f8); f_00462504(cpu);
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
pub fn f_00456809(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456809); }
 let mut pc: u32 = 0x456809;
 loop { match pc {
 0x456809 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff4u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  cpu.push(0x456830); f_00461d30(cpu);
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
pub fn f_00456841(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456841); }
 let mut pc: u32 = 0x456841;
 loop { match pc {
 0x456841 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x456848); f_00461cd8(cpu);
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
pub fn f_00456859(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456859); }
 let mut pc: u32 = 0x456859;
 loop { match pc {
 0x456859 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x456872); f_00461c34(cpu);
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
pub fn f_00456883(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456883); }
 let mut pc: u32 = 0x456883;
 loop { match pc {
 0x456883 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x456893); f_00461c08(cpu);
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
pub fn f_004568a4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4568a4); }
 let mut pc: u32 = 0x4568a4;
 loop { match pc {
 0x4568a4 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x4568b4); f_00461bdc(cpu);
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
pub fn f_004568c5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4568c5); }
 let mut pc: u32 = 0x4568c5;
 loop { match pc {
 0x4568c5 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x4568d5); f_00461bb0(cpu);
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
pub fn f_004568e6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4568e6); }
 let mut pc: u32 = 0x4568e6;
 loop { match pc {
 0x4568e6 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x4568ed); f_00461b6c(cpu);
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
pub fn f_004568fe(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4568fe); }
 let mut pc: u32 = 0x4568fe;
 loop { match pc {
 0x4568fe => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x456920); f_00461a94(cpu);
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
pub fn f_00456931(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456931); }
 let mut pc: u32 = 0x456931;
 loop { match pc {
 0x456931 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  cpu.push(0x45693b); f_004619e4(cpu);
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
pub fn f_0045694c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45694c); }
 let mut pc: u32 = 0x45694c;
 loop { match pc {
 0x45694c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x456953); f_004618d0(cpu);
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
pub fn f_00456964(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456964); }
 let mut pc: u32 = 0x456964;
 loop { match pc {
 0x456964 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  cpu.push(0x456984); f_00461674(cpu);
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
pub fn f_00456995(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456995); }
 let mut pc: u32 = 0x456995;
 loop { match pc {
 0x456995 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x45699e); f_0046164c(cpu);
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
pub fn f_004569af(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4569af); }
 let mut pc: u32 = 0x4569af;
 loop { match pc {
 0x4569af => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x4569be); f_00461528(cpu);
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
pub fn f_004569cf(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4569cf); }
 let mut pc: u32 = 0x4569cf;
 loop { match pc {
 0x4569cf => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0x1u32); }
  if !cpu.zf { pc = 0x4569e3; continue; }
  pc = 0x4569d4; continue;
 }
 0x4569d4 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x4569db); f_004415f8(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x456a3d; continue; }
  pc = 0x4569e3; continue;
 }
 0x4569e3 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, 0x10u32); }
  if cpu.zf { pc = 0x45787a; continue; }
  pc = 0x4569f1; continue;
 }
 0x4569f1 => {
  { let v: u32 = cpu.esp.wrapping_add(0xffffffe8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  cpu.push(0x456a2c); f_00461388(cpu);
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
 0x456a3d => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { cpu.and32(cpu.ebx, 0x10u32); }
  if cpu.zf { pc = 0x4578ca; continue; }
  pc = 0x456a51; continue;
 }
 0x456a51 => {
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
 0x45787a => {
  { let v: u32 = cpu.esp.wrapping_add(0xffffffe8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.edx = v; }
  { let v: u32 = 0xffffffffu32; cpu.ecx = v; }
  cpu.push(0x4578b9); f_00461388(cpu);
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
 0x4578ca => {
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
pub fn f_00456a62(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456a62); }
 let mut pc: u32 = 0x456a62;
 loop { match pc {
 0x456a62 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x456a69); f_00461370(cpu);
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
pub fn f_00456a7a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456a7a); }
 let mut pc: u32 = 0x456a7a;
 loop { match pc {
 0x456a7a => {
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x456a8f); f_00463b20(cpu);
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
pub fn f_00456a9d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456a9d); }
 let mut pc: u32 = 0x456a9d;
 loop { match pc {
 0x456a9d => {
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  cpu.push(0x456aa5); f_004612e4(cpu);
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
pub fn f_00456ab5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456ab5); }
 let mut pc: u32 = 0x456ab5;
 loop { match pc {
 0x456ab5 => {
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.eax = v; }
  cpu.push(0x456ac5); f_00460e84(cpu);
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
pub fn f_00456ad3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456ad3); }
 let mut pc: u32 = 0x456ad3;
 loop { match pc {
 0x456ad3 => {
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = 0x4u32; cpu.eax = v; }
  cpu.push(0x456ae3); f_00460e84(cpu);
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
pub fn f_00456af1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456af1); }
 let mut pc: u32 = 0x456af1;
 loop { match pc {
 0x456af1 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, 0x20u32); }
  if cpu.zf { pc = 0x4578db; continue; }
  pc = 0x456aff; continue;
 }
 0x456aff => {
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebx); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  cpu.push(0x456b10); f_00461294(cpu);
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
 0x4578db => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  cpu.push(0x4578e4); f_00461294(cpu);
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
pub fn f_00456b21(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456b21); }
 let mut pc: u32 = 0x456b21;
 loop { match pc {
 0x456b21 => {
  cpu.push(0x456b26); f_00461280(cpu);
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
pub fn f_00456b34(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456b34); }
 let mut pc: u32 = 0x456b34;
 loop { match pc {
 0x456b34 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  cpu.push(0x456b4a); f_00461250(cpu);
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
pub fn f_00456b5b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456b5b); }
 let mut pc: u32 = 0x456b5b;
 loop { match pc {
 0x456b5b => {
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5c9060u32, v); }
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
pub fn f_00456b74(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456b74); }
 let mut pc: u32 = 0x456b74;
 loop { match pc {
 0x456b74 => {
  cpu.push(0x456b79); f_00461234(cpu);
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
pub fn f_00456b87(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456b87); }
 let mut pc: u32 = 0x456b87;
 loop { match pc {
 0x456b87 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0x2u32); }
  if !cpu.zf { pc = 0x4578f5; continue; }
  pc = 0x456b90; continue;
 }
 0x456b90 => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  pc = 0x456b96; continue;
 }
 0x456b96 => {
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
 0x4578f5 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x45790c); f_00461154(cpu);
  cpu.poll(); pc = 0x456b96; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00456ba7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456ba7); }
 let mut pc: u32 = 0x456ba7;
 loop { match pc {
 0x456ba7 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  cpu.push(0x456bbd); f_004610bc(cpu);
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
pub fn f_00456bce(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456bce); }
 let mut pc: u32 = 0x456bce;
 loop { match pc {
 0x456bce => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  cpu.push(0x456be4); f_00461024(cpu);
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
pub fn f_00456bf5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456bf5); }
 let mut pc: u32 = 0x456bf5;
 loop { match pc {
 0x456bf5 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  cpu.push(0x456bff); f_00460ffc(cpu);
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
pub fn f_00456c10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456c10); }
 let mut pc: u32 = 0x456c10;
 loop { match pc {
 0x456c10 => {
  pc = 0x4576f0; continue;
 }
 0x4576f0 => {
  { let v: u32 = 0x47d9ffu32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x4576ff); f_0043e9ec(cpu);
  pc = 0x457751; continue;
 }
 0x457751 => {
  { let v: u32 = 0x47da1fu32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x457760); f_0043e9ec(cpu);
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
pub fn f_00456c15(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456c15); }
 let mut pc: u32 = 0x456c15;
 loop { match pc {
 0x456c15 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x456c1c); f_00460f90(cpu);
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
pub fn f_00456c2d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456c2d); }
 let mut pc: u32 = 0x456c2d;
 loop { match pc {
 0x456c2d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x456c34); f_00460f78(cpu);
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
pub fn f_00456c45(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456c45); }
 let mut pc: u32 = 0x456c45;
 loop { match pc {
 0x456c45 => {
  pc = 0x4576e1; continue;
 }
 0x4576e1 => {
  { let v: u32 = 0x47d9d2u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x4576f0); f_0043e9ec(cpu);
  { let v: u32 = 0x47d9ffu32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x4576ff); f_0043e9ec(cpu);
  pc = 0x457751; continue;
 }
 0x457751 => {
  { let v: u32 = 0x47da1fu32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x457760); f_0043e9ec(cpu);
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
pub fn f_00456c4a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456c4a); }
 let mut pc: u32 = 0x456c4a;
 loop { match pc {
 0x456c4a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x456c51); f_00460f08(cpu);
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
pub fn f_00456c61(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456c61); }
 let mut pc: u32 = 0x456c61;
 loop { match pc {
 0x456c61 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  cpu.push(0x456c6b); f_00460eec(cpu);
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
pub fn f_00456c7c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456c7c); }
 let mut pc: u32 = 0x456c7c;
 loop { match pc {
 0x456c7c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  cpu.push(0x456c89); f_00460e84(cpu);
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
pub fn f_00456c9a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456c9a); }
 let mut pc: u32 = 0x456c9a;
 loop { match pc {
 0x456c9a => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x456ca1); f_00460e40(cpu);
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
pub fn f_00456cb2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456cb2); }
 let mut pc: u32 = 0x456cb2;
 loop { match pc {
 0x456cb2 => {
  cpu.push(0x456cb7); f_00460e18(cpu);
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
pub fn f_00456cc7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456cc7); }
 let mut pc: u32 = 0x456cc7;
 loop { match pc {
 0x456cc7 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  cpu.push(0x456cd1); f_00460dfc(cpu);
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
pub fn f_00456ce2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456ce2); }
 let mut pc: u32 = 0x456ce2;
 loop { match pc {
 0x456ce2 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  cpu.push(0x456cef); f_00460dd8(cpu);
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
pub fn f_00456d00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456d00); }
 let mut pc: u32 = 0x456d00;
 loop { match pc {
 0x456d00 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x456d07); f_00460dc0(cpu);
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
pub fn f_00456d18(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456d18); }
 let mut pc: u32 = 0x456d18;
 loop { match pc {
 0x456d18 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0x1u32); }
  if !cpu.zf { pc = 0x456d36; continue; }
  pc = 0x456d1d; continue;
 }
 0x456d1d => {
  { let v: u32 = cpu.r32(0xbcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x456d36; continue; }
  pc = 0x456d27; continue;
 }
 0x456d27 => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x456d34); f_00458b74(cpu);
  pc = 0x456d40; continue;
 }
 0x456d36 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  cpu.push(0x456d40); f_00460d48(cpu);
  pc = 0x456d40; continue;
 }
 0x456d40 => {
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
pub fn f_00456d51(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456d51); }
 let mut pc: u32 = 0x456d51;
 loop { match pc {
 0x456d51 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x456d58); f_00460d30(cpu);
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
pub fn f_00456d69(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456d69); }
 let mut pc: u32 = 0x456d69;
 loop { match pc {
 0x456d69 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x456d70); f_00460d18(cpu);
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
pub fn f_00456d81(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456d81); }
 let mut pc: u32 = 0x456d81;
 loop { match pc {
 0x456d81 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x456d88); f_00460d00(cpu);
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
pub fn f_00456d99(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456d99); }
 let mut pc: u32 = 0x456d99;
 loop { match pc {
 0x456d99 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x456da0); f_00460ce8(cpu);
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
pub fn f_00456db1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456db1); }
 let mut pc: u32 = 0x456db1;
 loop { match pc {
 0x456db1 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x456db8); f_00460cd0(cpu);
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
pub fn f_00456dc9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456dc9); }
 let mut pc: u32 = 0x456dc9;
 loop { match pc {
 0x456dc9 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.edi)), 0x1u32); }
  if !cpu.zf { pc = 0x456de7; continue; }
  pc = 0x456dce; continue;
 }
 0x456dce => {
  { let v: u32 = cpu.r32(0xbcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x456de7; continue; }
  pc = 0x456dd8; continue;
 }
 0x456dd8 => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x456de5); f_00458b74(cpu);
  pc = 0x456dee; continue;
 }
 0x456de7 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x456dee); f_00460cb8(cpu);
  pc = 0x456dee; continue;
 }
 0x456dee => {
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
pub fn f_00456dff(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456dff); }
 let mut pc: u32 = 0x456dff;
 loop { match pc {
 0x456dff => {
  cpu.push(0x456e04); f_00460ca4(cpu);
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
pub fn f_00456e14(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456e14); }
 let mut pc: u32 = 0x456e14;
 loop { match pc {
 0x456e14 => {
  cpu.push(0x456e19); f_00431bcc(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x457911; continue; }
  pc = 0x456e21; continue;
 }
 0x456e21 => {
  cpu.push(0x456e26); f_004638b8(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x456e28; continue;
 }
 0x456e28 => {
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
 0x457911 => {
  cpu.push(0x457916); f_00460c90(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  cpu.poll(); pc = 0x456e28; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00456e36(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456e36); }
 let mut pc: u32 = 0x456e36;
 loop { match pc {
 0x456e36 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x456e3d); f_00460c70(cpu);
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
pub fn f_00456e4d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456e4d); }
 let mut pc: u32 = 0x456e4d;
 loop { match pc {
 0x456e4d => {
  cpu.push(0x456e52); f_00460c5c(cpu);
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
pub fn f_00456e62(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456e62); }
 let mut pc: u32 = 0x456e62;
 loop { match pc {
 0x456e62 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x456e69); f_00460c44(cpu);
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
pub fn f_00456e7a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456e7a); }
 let mut pc: u32 = 0x456e7a;
 loop { match pc {
 0x456e7a => {
  pc = 0x4576d2; continue;
 }
 0x4576d2 => {
  { let v: u32 = 0x47d9a5u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x4576e1); f_0043e9ec(cpu);
  { let v: u32 = 0x47d9d2u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x4576f0); f_0043e9ec(cpu);
  { let v: u32 = 0x47d9ffu32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x4576ff); f_0043e9ec(cpu);
  pc = 0x457751; continue;
 }
 0x457751 => {
  { let v: u32 = 0x47da1fu32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x457760); f_0043e9ec(cpu);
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
pub fn f_00456e7f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456e7f); }
 let mut pc: u32 = 0x456e7f;
 loop { match pc {
 0x456e7f => {
  pc = 0x4576c3; continue;
 }
 0x4576c3 => {
  { let v: u32 = 0x47d984u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x4576d2); f_0043e9ec(cpu);
  { let v: u32 = 0x47d9a5u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x4576e1); f_0043e9ec(cpu);
  { let v: u32 = 0x47d9d2u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x4576f0); f_0043e9ec(cpu);
  { let v: u32 = 0x47d9ffu32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x4576ff); f_0043e9ec(cpu);
  pc = 0x457751; continue;
 }
 0x457751 => {
  { let v: u32 = 0x47da1fu32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x457760); f_0043e9ec(cpu);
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
pub fn f_00456e84(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456e84); }
 let mut pc: u32 = 0x456e84;
 loop { match pc {
 0x456e84 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  cpu.push(0x456e91); f_00460c08(cpu);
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
pub fn f_00456ea2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456ea2); }
 let mut pc: u32 = 0x456ea2;
 loop { match pc {
 0x456ea2 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x456ea9); f_00460bf0(cpu);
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
pub fn f_00456eb9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456eb9); }
 let mut pc: u32 = 0x456eb9;
 loop { match pc {
 0x456eb9 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x456ec0); f_00460bd8(cpu);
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
pub fn f_00456ed1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456ed1); }
 let mut pc: u32 = 0x456ed1;
 loop { match pc {
 0x456ed1 => {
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
pub fn f_00456ee2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456ee2); }
 let mut pc: u32 = 0x456ee2;
 loop { match pc {
 0x456ee2 => {
  cpu.push(0x456ee7); f_00460bc4(cpu);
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
pub fn f_00456ef5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456ef5); }
 let mut pc: u32 = 0x456ef5;
 loop { match pc {
 0x456ef5 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  cpu.push(0x456eff); f_0046164c(cpu);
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
pub fn f_00456f10(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456f10); }
 let mut pc: u32 = 0x456f10;
 loop { match pc {
 0x456f10 => {
  cpu.push(0x456f15); f_00460b98(cpu);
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
pub fn f_00456f23(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456f23); }
 let mut pc: u32 = 0x456f23;
 loop { match pc {
 0x456f23 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  cpu.push(0x456f2d); f_00460a98(cpu);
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
pub fn f_00456f3e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456f3e); }
 let mut pc: u32 = 0x456f3e;
 loop { match pc {
 0x456f3e => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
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
pub fn f_00456f51(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456f51); }
 let mut pc: u32 = 0x456f51;
 loop { match pc {
 0x456f51 => {
  pc = 0x4576b4; continue;
 }
 0x4576b4 => {
  { let v: u32 = 0x47d964u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x4576c3); f_0043e9ec(cpu);
  { let v: u32 = 0x47d984u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x4576d2); f_0043e9ec(cpu);
  { let v: u32 = 0x47d9a5u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x4576e1); f_0043e9ec(cpu);
  { let v: u32 = 0x47d9d2u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x4576f0); f_0043e9ec(cpu);
  { let v: u32 = 0x47d9ffu32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x4576ff); f_0043e9ec(cpu);
  pc = 0x457751; continue;
 }
 0x457751 => {
  { let v: u32 = 0x47da1fu32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x457760); f_0043e9ec(cpu);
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
pub fn f_00456f56(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456f56); }
 let mut pc: u32 = 0x456f56;
 loop { match pc {
 0x456f56 => {
  pc = 0x4576a5; continue;
 }
 0x4576a5 => {
  { let v: u32 = 0x47d943u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x4576b4); f_0043e9ec(cpu);
  { let v: u32 = 0x47d964u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x4576c3); f_0043e9ec(cpu);
  { let v: u32 = 0x47d984u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x4576d2); f_0043e9ec(cpu);
  { let v: u32 = 0x47d9a5u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x4576e1); f_0043e9ec(cpu);
  { let v: u32 = 0x47d9d2u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x4576f0); f_0043e9ec(cpu);
  { let v: u32 = 0x47d9ffu32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x4576ff); f_0043e9ec(cpu);
  pc = 0x457751; continue;
 }
 0x457751 => {
  { let v: u32 = 0x47da1fu32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x457760); f_0043e9ec(cpu);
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
pub fn f_00456f5b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456f5b); }
 let mut pc: u32 = 0x456f5b;
 loop { match pc {
 0x456f5b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x456f62); f_00460a80(cpu);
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
pub fn f_00456f73(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456f73); }
 let mut pc: u32 = 0x456f73;
 loop { match pc {
 0x456f73 => {
  cpu.push(0x456f78); f_00460a68(cpu);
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
pub fn f_00456f86(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456f86); }
 let mut pc: u32 = 0x456f86;
 loop { match pc {
 0x456f86 => {
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x5u32); }
  if cpu.zf { pc = 0x456f97; continue; }
  pc = 0x456f8e; continue;
 }
 0x456f8e => {
  { cpu.sub32(cpu.eax, 0x6u32); }
  if !cpu.zf { pc = 0x45791d; continue; }
  pc = 0x456f97; continue;
 }
 0x456f97 => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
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
 0x45791d => {
  { let v: u32 = 0x47d8a8u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45792c); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x456f97; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00456faa(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456faa); }
 let mut pc: u32 = 0x456faa;
 loop { match pc {
 0x456faa => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x456fb1); f_00460a34(cpu);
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
pub fn f_00456fc2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456fc2); }
 let mut pc: u32 = 0x456fc2;
 loop { match pc {
 0x456fc2 => {
  cpu.push(0x456fc7); f_00460a08(cpu);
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
pub fn f_00456fd5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456fd5); }
 let mut pc: u32 = 0x456fd5;
 loop { match pc {
 0x456fd5 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x456fdc); f_004609c8(cpu);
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
pub fn f_00456fed(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x456fed); }
 let mut pc: u32 = 0x456fed;
 loop { match pc {
 0x456fed => {
  cpu.push(0x456ff2); f_00460998(cpu);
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
pub fn f_00457000(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457000); }
 let mut pc: u32 = 0x457000;
 loop { match pc {
 0x457000 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x457007); f_00460980(cpu);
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
pub fn f_00457018(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457018); }
 let mut pc: u32 = 0x457018;
 loop { match pc {
 0x457018 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x45701f); f_00460968(cpu);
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
pub fn f_00457030(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457030); }
 let mut pc: u32 = 0x457030;
 loop { match pc {
 0x457030 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x457037); f_00460938(cpu);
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
pub fn f_00457048(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457048); }
 let mut pc: u32 = 0x457048;
 loop { match pc {
 0x457048 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x45704f); f_00460920(cpu);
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
pub fn f_00457060(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457060); }
 let mut pc: u32 = 0x457060;
 loop { match pc {
 0x457060 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  cpu.push(0x45706d); f_004608fc(cpu);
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
pub fn f_0045707e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45707e); }
 let mut pc: u32 = 0x45707e;
 loop { match pc {
 0x45707e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x457085); f_004608dc(cpu);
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
pub fn f_00457096(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457096); }
 let mut pc: u32 = 0x457096;
 loop { match pc {
 0x457096 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  cpu.push(0x4570a3); f_004608b8(cpu);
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
pub fn f_004570b4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4570b4); }
 let mut pc: u32 = 0x4570b4;
 loop { match pc {
 0x4570b4 => {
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
  cpu.push(0x4570e6); f_0046086c(cpu);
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
pub fn f_004570f7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4570f7); }
 let mut pc: u32 = 0x4570f7;
 loop { match pc {
 0x4570f7 => {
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
  cpu.push(0x457129); f_00460820(cpu);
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
pub fn f_0045713a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45713a); }
 let mut pc: u32 = 0x45713a;
 loop { match pc {
 0x45713a => {
  { let v: u32 = 0x2au32; cpu.eax = v; }
  cpu.push(0x457144); f_004607e8(cpu);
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
pub fn f_00457154(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457154); }
 let mut pc: u32 = 0x457154;
 loop { match pc {
 0x457154 => {
  { let v: u32 = 0x29u32; cpu.eax = v; }
  cpu.push(0x45715e); f_004607e8(cpu);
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
pub fn f_0045716e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45716e); }
 let mut pc: u32 = 0x45716e;
 loop { match pc {
 0x45716e => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x457175); f_004607a8(cpu);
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
pub fn f_00457186(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457186); }
 let mut pc: u32 = 0x457186;
 loop { match pc {
 0x457186 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x45718d); f_00460790(cpu);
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
pub fn f_0045719e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45719e); }
 let mut pc: u32 = 0x45719e;
 loop { match pc {
 0x45719e => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x4571b7); f_004606b8(cpu);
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
pub fn f_004571c8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4571c8); }
 let mut pc: u32 = 0x4571c8;
 loop { match pc {
 0x4571c8 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x4571cf); f_00460664(cpu);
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
pub fn f_004571e0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4571e0); }
 let mut pc: u32 = 0x4571e0;
 loop { match pc {
 0x4571e0 => {
  cpu.push(0x4571e5); f_00460648(cpu);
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
pub fn f_004571f3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4571f3); }
 let mut pc: u32 = 0x4571f3;
 loop { match pc {
 0x4571f3 => {
  cpu.push(0x4571f8); f_0046060c(cpu);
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
pub fn f_00457206(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457206); }
 let mut pc: u32 = 0x457206;
 loop { match pc {
 0x457206 => {
  cpu.push(0x45720b); f_004605f4(cpu);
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
pub fn f_00457219(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457219); }
 let mut pc: u32 = 0x457219;
 loop { match pc {
 0x457219 => {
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
pub fn f_0045722a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45722a); }
 let mut pc: u32 = 0x45722a;
 loop { match pc {
 0x45722a => {
  pc = 0x457696; continue;
 }
 0x457696 => {
  { let v: u32 = 0x47d925u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x4576a5); f_0043e9ec(cpu);
  { let v: u32 = 0x47d943u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x4576b4); f_0043e9ec(cpu);
  { let v: u32 = 0x47d964u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x4576c3); f_0043e9ec(cpu);
  { let v: u32 = 0x47d984u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x4576d2); f_0043e9ec(cpu);
  { let v: u32 = 0x47d9a5u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x4576e1); f_0043e9ec(cpu);
  { let v: u32 = 0x47d9d2u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x4576f0); f_0043e9ec(cpu);
  { let v: u32 = 0x47d9ffu32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x4576ff); f_0043e9ec(cpu);
  pc = 0x457751; continue;
 }
 0x457751 => {
  { let v: u32 = 0x47da1fu32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x457760); f_0043e9ec(cpu);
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
pub fn f_0045722f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45722f); }
 let mut pc: u32 = 0x45722f;
 loop { match pc {
 0x45722f => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x45723f); f_0046058c(cpu);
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
pub fn f_00457250(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457250); }
 let mut pc: u32 = 0x457250;
 loop { match pc {
 0x457250 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  cpu.push(0x45725d); f_00460554(cpu);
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
pub fn f_0045726e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45726e); }
 let mut pc: u32 = 0x45726e;
 loop { match pc {
 0x45726e => {
  cpu.push(0x457273); f_00460524(cpu);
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
pub fn f_00457281(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457281); }
 let mut pc: u32 = 0x457281;
 loop { match pc {
 0x457281 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x457288); f_0046050c(cpu);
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
pub fn f_00457299(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457299); }
 let mut pc: u32 = 0x457299;
 loop { match pc {
 0x457299 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x4572a0); f_004604f4(cpu);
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
pub fn f_004572b1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4572b1); }
 let mut pc: u32 = 0x4572b1;
 loop { match pc {
 0x4572b1 => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.edx, 0x1u32); }
  if !cpu.zf { pc = 0x4572dc; continue; }
  pc = 0x4572be; continue;
 }
 0x4572be => {
  { let v: u32 = cpu.r32(0xbcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4572dc; continue; }
  pc = 0x4572c8; continue;
 }
 0x4572c8 => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x4572d5); f_00458b74(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x4572fa; continue;
 }
 0x4572dc => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x4572f5); f_004629ac(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x4572fa; continue;
 }
 0x4572fa => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45730d; continue; }
  pc = 0x457303; continue;
 }
 0x457303 => {
  cpu.push(0x457308); f_0045c584(cpu);
  cpu.push(0x45730d); f_0045c3cc(cpu);
  pc = 0x45730d; continue;
 }
 0x45730d => {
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
pub fn f_0045731e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45731e); }
 let mut pc: u32 = 0x45731e;
 loop { match pc {
 0x45731e => {
  pc = 0x457687; continue;
 }
 0x457687 => {
  { let v: u32 = 0x47d904u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x457696); f_0043e9ec(cpu);
  { let v: u32 = 0x47d925u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x4576a5); f_0043e9ec(cpu);
  { let v: u32 = 0x47d943u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x4576b4); f_0043e9ec(cpu);
  { let v: u32 = 0x47d964u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x4576c3); f_0043e9ec(cpu);
  { let v: u32 = 0x47d984u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x4576d2); f_0043e9ec(cpu);
  { let v: u32 = 0x47d9a5u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x4576e1); f_0043e9ec(cpu);
  { let v: u32 = 0x47d9d2u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x4576f0); f_0043e9ec(cpu);
  { let v: u32 = 0x47d9ffu32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x4576ff); f_0043e9ec(cpu);
  pc = 0x457751; continue;
 }
 0x457751 => {
  { let v: u32 = 0x47da1fu32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x457760); f_0043e9ec(cpu);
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
pub fn f_00457323(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457323); }
 let mut pc: u32 = 0x457323;
 loop { match pc {
 0x457323 => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.edx, 0x1u32); }
  if !cpu.zf { pc = 0x45734e; continue; }
  pc = 0x457330; continue;
 }
 0x457330 => {
  { let v: u32 = cpu.r32(0xbcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45734e; continue; }
  pc = 0x45733a; continue;
 }
 0x45733a => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x457347); f_00458b74(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x457363; continue;
 }
 0x45734e => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x45735e); f_0046297c(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x457363; continue;
 }
 0x457363 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x457376; continue; }
  pc = 0x45736c; continue;
 }
 0x45736c => {
  cpu.push(0x457371); f_0045c584(cpu);
  cpu.push(0x457376); f_0045c3cc(cpu);
  pc = 0x457376; continue;
 }
 0x457376 => {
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
pub fn f_00457387(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457387); }
 let mut pc: u32 = 0x457387;
 loop { match pc {
 0x457387 => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.edx, 0x1u32); }
  if !cpu.zf { pc = 0x4573b2; continue; }
  pc = 0x457394; continue;
 }
 0x457394 => {
  { let v: u32 = cpu.r32(0xbcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4573b2; continue; }
  pc = 0x45739e; continue;
 }
 0x45739e => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x4573ab); f_00458b74(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x4573c7; continue;
 }
 0x4573b2 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x4573c2); f_0046294c(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x4573c7; continue;
 }
 0x4573c7 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4573da; continue; }
  pc = 0x4573d0; continue;
 }
 0x4573d0 => {
  cpu.push(0x4573d5); f_0045c584(cpu);
  cpu.push(0x4573da); f_0045c3cc(cpu);
  pc = 0x4573da; continue;
 }
 0x4573da => {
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
pub fn f_004573eb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4573eb); }
 let mut pc: u32 = 0x4573eb;
 loop { match pc {
 0x4573eb => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.edx, 0x1u32); }
  if !cpu.zf { pc = 0x457416; continue; }
  pc = 0x4573f8; continue;
 }
 0x4573f8 => {
  { let v: u32 = cpu.r32(0xbcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x457416; continue; }
  pc = 0x457402; continue;
 }
 0x457402 => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x45740f); f_00458b74(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x45742b; continue;
 }
 0x457416 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x457426); f_0046291c(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x45742b; continue;
 }
 0x45742b => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45743e; continue; }
  pc = 0x457434; continue;
 }
 0x457434 => {
  cpu.push(0x457439); f_0045c584(cpu);
  cpu.push(0x45743e); f_0045c3cc(cpu);
  pc = 0x45743e; continue;
 }
 0x45743e => {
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
pub fn f_0045744f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45744f); }
 let mut pc: u32 = 0x45744f;
 loop { match pc {
 0x45744f => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.edx, 0x1u32); }
  if !cpu.zf { pc = 0x45747a; continue; }
  pc = 0x45745c; continue;
 }
 0x45745c => {
  { let v: u32 = cpu.r32(0xbcu32.wrapping_add(cpu.esi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45747a; continue; }
  pc = 0x457466; continue;
 }
 0x457466 => {
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.edi), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x457473); f_00458b74(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x457498; continue;
 }
 0x45747a => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xb0u32.wrapping_add(cpu.esi)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.esi)); cpu.ecx = v; }
  cpu.push(0x457493); f_00462890(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edx), v); }
  pc = 0x457498; continue;
 }
 0x457498 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4574ab; continue; }
  pc = 0x4574a1; continue;
 }
 0x4574a1 => {
  cpu.push(0x4574a6); f_0045c584(cpu);
  cpu.push(0x4574ab); f_0045c3cc(cpu);
  pc = 0x4574ab; continue;
 }
 0x4574ab => {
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
pub fn f_004574bc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4574bc); }
 let mut pc: u32 = 0x4574bc;
 loop { match pc {
 0x4574bc => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  cpu.push(0x4574c9); f_004604ac(cpu);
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
pub fn f_004574da(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4574da); }
 let mut pc: u32 = 0x4574da;
 loop { match pc {
 0x4574da => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x4574e1); f_00460468(cpu);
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
pub fn f_004574f2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4574f2); }
 let mut pc: u32 = 0x4574f2;
 loop { match pc {
 0x4574f2 => {
  { cpu.sub32(cpu.r32(0x10u32.wrapping_add(cpu.esi)), 0x2u32); }
  if cpu.zf { pc = 0x457931; continue; }
  pc = 0x4574fc; continue;
 }
 0x4574fc => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x457503); f_00460450(cpu);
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
 0x457931 => {
  { let v: u32 = 0x47d875u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x457940); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x4574fc; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00457514(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457514); }
 let mut pc: u32 = 0x457514;
 loop { match pc {
 0x457514 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x45751b); f_00460438(cpu);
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
pub fn f_0045752c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45752c); }
 let mut pc: u32 = 0x45752c;
 loop { match pc {
 0x45752c => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.eax = v; }
  cpu.push(0x457538); f_004603ec(cpu);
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
pub fn f_00457549(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457549); }
 let mut pc: u32 = 0x457549;
 loop { match pc {
 0x457549 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0x4u32; cpu.eax = v; }
  cpu.push(0x457555); f_004603ec(cpu);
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
pub fn f_00457566(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457566); }
 let mut pc: u32 = 0x457566;
 loop { match pc {
 0x457566 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0x7u32; cpu.eax = v; }
  cpu.push(0x457572); f_004603ec(cpu);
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
pub fn f_00457583(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457583); }
 let mut pc: u32 = 0x457583;
 loop { match pc {
 0x457583 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  cpu.push(0x45758f); f_004603ec(cpu);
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
pub fn f_004575a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4575a0); }
 let mut pc: u32 = 0x4575a0;
 loop { match pc {
 0x4575a0 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.push(0x4575ac); f_004603ec(cpu);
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
pub fn f_004575bd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4575bd); }
 let mut pc: u32 = 0x4575bd;
 loop { match pc {
 0x4575bd => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0x8u32; cpu.eax = v; }
  cpu.push(0x4575c9); f_004603ec(cpu);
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
pub fn f_004575da(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4575da); }
 let mut pc: u32 = 0x4575da;
 loop { match pc {
 0x4575da => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  cpu.push(0x4575e4); f_004603e0(cpu);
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
pub fn f_004575f5(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4575f5); }
 let mut pc: u32 = 0x4575f5;
 loop { match pc {
 0x4575f5 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x4575fc); f_004603c8(cpu);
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
pub fn f_0045760d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45760d); }
 let mut pc: u32 = 0x45760d;
 loop { match pc {
 0x45760d => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x457614); f_004603b0(cpu);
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
pub fn f_00457625(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457625); }
 let mut pc: u32 = 0x457625;
 loop { match pc {
 0x457625 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0x7u32; cpu.eax = v; }
  cpu.push(0x457631); f_00460378(cpu);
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
pub fn f_00457641(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457641); }
 let mut pc: u32 = 0x457641;
 loop { match pc {
 0x457641 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0x6u32; cpu.eax = v; }
  cpu.push(0x45764d); f_00460378(cpu);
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
pub fn f_0045765d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45765d); }
 let mut pc: u32 = 0x45765d;
 loop { match pc {
 0x45765d => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  cpu.push(0x457667); f_0046035c(cpu);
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
pub fn f_00457678(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457678); }
 let mut pc: u32 = 0x457678;
 loop { match pc {
 0x457678 => {
  { let v: u32 = 0x47d8e4u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x457687); f_0043e9ec(cpu);
  { let v: u32 = 0x47d904u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x457696); f_0043e9ec(cpu);
  { let v: u32 = 0x47d925u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x4576a5); f_0043e9ec(cpu);
  { let v: u32 = 0x47d943u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x4576b4); f_0043e9ec(cpu);
  { let v: u32 = 0x47d964u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x4576c3); f_0043e9ec(cpu);
  { let v: u32 = 0x47d984u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x4576d2); f_0043e9ec(cpu);
  { let v: u32 = 0x47d9a5u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x4576e1); f_0043e9ec(cpu);
  { let v: u32 = 0x47d9d2u32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x4576f0); f_0043e9ec(cpu);
  { let v: u32 = 0x47d9ffu32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x4576ff); f_0043e9ec(cpu);
  pc = 0x457751; continue;
 }
 0x457751 => {
  { let v: u32 = 0x47da1fu32; cpu.edx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x457760); f_0043e9ec(cpu);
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
pub fn f_00457704(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457704); }
 let mut pc: u32 = 0x457704;
 loop { match pc {
 0x457704 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  cpu.push(0x45770e); f_00460340(cpu);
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
pub fn f_0045771f(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45771f); }
 let mut pc: u32 = 0x45771f;
 loop { match pc {
 0x45771f => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x457726); f_00460304(cpu);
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
pub fn f_00457736(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457736); }
 let mut pc: u32 = 0x457736;
 loop { match pc {
 0x457736 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  cpu.push(0x457740); f_0046029c(cpu);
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
pub fn f_00457948(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457948); }
 let mut pc: u32 = 0x457948;
 loop { match pc {
 0x457948 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 16u32); cpu.ecx = v; }
  { let v: u32 = cpu.sar32(cpu.ecx, 16u32); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.eax | cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 16u32); cpu.eax = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045797c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45797c); }
 let mut pc: u32 = 0x45797c;
 loop { match pc {
 0x45797c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = cpu.r8(0x1u32.wrapping_add(cpu.edx)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = cpu.r8(0x2u32.wrapping_add(cpu.edx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shl32(cpu.eax, 8u32); cpu.eax = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 16u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax | cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u8 = cpu.r8(0x3u32.wrapping_add(cpu.edx)); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.shl32(cpu.ecx, 24u32); cpu.ecx = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.edx)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.ecx | cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax | cpu.ecx; cpu.eax = v; }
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
pub fn f_004579b8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4579b8); }
 let mut pc: u32 = 0x4579b8;
 loop { match pc {
 0x4579b8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x4579d2; continue; }
  pc = 0x4579ce; continue;
 }
 0x4579ce => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x4579d7; continue;
 }
 0x4579d2 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x4579d7; continue;
 }
 0x4579d7 => {
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x458889; continue; }
  pc = 0x4579e4; continue;
 }
 0x4579e4 => {
  cpu.push(0x4579e9); f_0045c584(cpu);
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.zf { pc = 0x457a35; continue; }
  pc = 0x4579ed; continue;
 }
 0x4579ed => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47d846u32; cpu.edx = v; }
  { let v = 0x6aau32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47d82bu32; cpu.push(v); }
  cpu.push(0x457a05); f_00442884(cpu);
  { let v: u32 = 0x47d846u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x6aau32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47d858u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x457a23); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x457a35); f_0043e9ec(cpu);
  pc = 0x457a35; continue;
 }
 0x457a35 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x457a3c); f_004553d0(cpu);
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  pc = 0x457a3f; continue;
 }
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
 0x458889 => {
  { let v: u32 = 0x47da77u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x458898); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  cpu.poll(); pc = 0x4579e4; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00457a69(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457a69); }
 let mut pc: u32 = 0x457a69;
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
 0x457a69 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xacu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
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
pub fn f_00457a87(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457a87); }
 let mut pc: u32 = 0x457a87;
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
 0x457a87 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xb0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x45874a; continue;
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
pub fn f_00457a9a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457a9a); }
 let mut pc: u32 = 0x457a9a;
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
 0x457a9a => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c9060u32, v); }
  cpu.push(0x457aa9); f_0044f91c(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xb0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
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
pub fn f_00457aba(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457aba); }
 let mut pc: u32 = 0x457aba;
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
 0x457aba => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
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
pub fn f_00457ae0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457ae0); }
 let mut pc: u32 = 0x457ae0;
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
 0x457ae0 => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.edx = v; }
  { let v: u32 = cpu.neg32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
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
pub fn f_00457afb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457afb); }
 let mut pc: u32 = 0x457afb;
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
 0x457afb => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.edx = v; }
  { let v: u32 = cpu.edx ^ 0xffffffffu32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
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
pub fn f_00457b17(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457b17); }
 let mut pc: u32 = 0x457b17;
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
 0x457b17 => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x457b29; continue; }
  pc = 0x457b25; continue;
 }
 0x457b25 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x457b2e; continue;
 }
 0x457b29 => {
  { let v: u32 = 0x1u32; cpu.edx = v; }
  pc = 0x457b2e; continue;
 }
 0x457b2e => {
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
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
pub fn f_00457b3d(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457b3d); }
 let mut pc: u32 = 0x457b3d;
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
 0x457b3d => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x457b5a; continue; }
  pc = 0x457b52; continue;
 }
 0x457b52 => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  pc = 0x457b68; continue;
 }
 0x457b5a => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x457b6c; continue; }
  pc = 0x457b68; continue;
 }
 0x457b68 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x457b71; continue;
 }
 0x457b6c => {
  { let v: u32 = 0x1u32; cpu.edx = v; }
  pc = 0x457b71; continue;
 }
 0x457b71 => {
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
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
pub fn f_00457b80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457b80); }
 let mut pc: u32 = 0x457b80;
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
 0x457b80 => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(4))) ^ cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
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
pub fn f_00457ba6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457ba6); }
 let mut pc: u32 = 0x457ba6;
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
 0x457ba6 => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(4))) | cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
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
pub fn f_00457bcc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457bcc); }
 let mut pc: u32 = 0x457bcc;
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
 0x457bcc => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(4))) & cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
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
pub fn f_00457bf2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457bf2); }
 let mut pc: u32 = 0x457bf2;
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
 0x457bf2 => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = 0xffffffffu32; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edi.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = 0x0u32; cpu.edx = v; }
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if cpu.zf { pc = 0x457c1a; continue; }
  pc = 0x457c17; continue;
 }
 0x457c17 => {
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.esi; cpu.idiv32(v); }
  pc = 0x457c1a; continue;
 }
 0x457c1a => {
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edi.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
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
pub fn f_00457c29(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457c29); }
 let mut pc: u32 = 0x457c29;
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
 0x457c29 => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = 0xffffffffu32; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.esi.wrapping_mul(4))); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edi.wrapping_mul(4))); cpu.eax = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.esi; cpu.idiv32(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edi.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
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
pub fn f_00457c56(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457c56); }
 let mut pc: u32 = 0x457c56;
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
 0x457c56 => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.esi = v; }
  { let v: u32 = cpu.imul2_32(cpu.eax, cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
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
pub fn f_00457c83(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457c83); }
 let mut pc: u32 = 0x457c83;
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
 0x457c83 => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x457caa; continue; }
  pc = 0x457c98; continue;
 }
 0x457c98 => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x457cb0; continue; }
  pc = 0x457ca6; continue;
 }
 0x457ca6 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x457cb5; continue;
 }
 0x457caa => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  pc = 0x457cb0; continue;
 }
 0x457cb0 => {
  { let v: u32 = 0x1u32; cpu.edx = v; }
  pc = 0x457cb5; continue;
 }
 0x457cb5 => {
  { let v: u32 = cpu.edx; cpu.w32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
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
pub fn f_00457cc4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457cc4); }
 let mut pc: u32 = 0x457cc4;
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
 0x457cc4 => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_sub(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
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
pub fn f_00457cf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457cf0); }
 let mut pc: u32 = 0x457cf0;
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
 0x457cf0 => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(4))).wrapping_add(cpu.eax); cpu.w32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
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
pub fn f_00457d16(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457d16); }
 let mut pc: u32 = 0x457d16;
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
 0x457d16 => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x457d39; continue; }
  pc = 0x457d35; continue;
 }
 0x457d35 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x457d3e; continue;
 }
 0x457d39 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x457d3e; continue;
 }
 0x457d3e => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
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
pub fn f_00457d53(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457d53); }
 let mut pc: u32 = 0x457d53;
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
 0x457d53 => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x457d76; continue; }
  pc = 0x457d72; continue;
 }
 0x457d72 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x457d7b; continue;
 }
 0x457d76 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x457d7b; continue;
 }
 0x457d7b => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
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
pub fn f_00457d90(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457d90); }
 let mut pc: u32 = 0x457d90;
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
 0x457d90 => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if !cpu.zf { pc = 0x457db3; continue; }
  pc = 0x457daf; continue;
 }
 0x457daf => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x457db8; continue;
 }
 0x457db3 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x457db8; continue;
 }
 0x457db8 => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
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
pub fn f_00457dcd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457dcd); }
 let mut pc: u32 = 0x457dcd;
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
 0x457dcd => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x457df0; continue; }
  pc = 0x457dec; continue;
 }
 0x457dec => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x457df5; continue;
 }
 0x457df0 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x457df5; continue;
 }
 0x457df5 => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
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
pub fn f_00457e0a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457e0a); }
 let mut pc: u32 = 0x457e0a;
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
 0x457e0a => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x457e2d; continue; }
  pc = 0x457e29; continue;
 }
 0x457e29 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x457e32; continue;
 }
 0x457e2d => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x457e32; continue;
 }
 0x457e32 => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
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
pub fn f_00457e47(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457e47); }
 let mut pc: u32 = 0x457e47;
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
 0x457e47 => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if cpu.zf { pc = 0x457e6a; continue; }
  pc = 0x457e66; continue;
 }
 0x457e66 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x457e6f; continue;
 }
 0x457e6a => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  pc = 0x457e6f; continue;
 }
 0x457e6f => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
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
pub fn f_00457e84(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457e84); }
 let mut pc: u32 = 0x457e84;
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
 0x457e84 => {
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0xa8u32.wrapping_add(cpu.ebx))); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x457e91); f_0045797c(cpu);
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xa8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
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
pub fn f_00457eb9(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457eb9); }
 let mut pc: u32 = 0x457eb9;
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
 0x457eb9 => {
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x28u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xa8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x24u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xa4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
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
pub fn f_00457eeb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457eeb); }
 let mut pc: u32 = 0x457eeb;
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
 0x457eeb => {
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  cpu.push(0x457efb); f_0045797c(cpu);
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edi.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x457f12); f_004559bc(cpu);
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xa8u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x457f36); f_004553d0(cpu);
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 0x1u32); }
  if cpu.zf { pc = 0x457f47; continue; }
  pc = 0x457f3c; continue;
 }
 0x457f3c => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
 }
 0x457f47 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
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
pub fn f_00457f57(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457f57); }
 let mut pc: u32 = 0x457f57;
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
 0x457f57 => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x2cu32.wrapping_add(cpu.ebx).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xa4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  cpu.push(0x457fa3); f_0045797c(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xa8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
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
pub fn f_00457fb4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457fb4); }
 let mut pc: u32 = 0x457fb4;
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
 0x457fb4 => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x5c28a8u32); cpu.esi = v; }
  cpu.push(0x457fde); f_0045797c(cpu);
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xa8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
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
pub fn f_00457ffb(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x457ffb); }
 let mut pc: u32 = 0x457ffb;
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
 0x457ffb => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.esi = v; }
  cpu.push(0x45801f); f_0045797c(cpu);
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xa8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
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
pub fn f_00458045(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x458045); }
 let mut pc: u32 = 0x458045;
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
 0x458045 => {
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c28a8u32); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  cpu.push(0x458058); f_0045797c(cpu);
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.edx); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x24u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xa8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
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
pub fn f_0045808c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45808c); }
 let mut pc: u32 = 0x45808c;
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
 0x45808c => {
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0xa8u32.wrapping_add(cpu.ebx))); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x458099); f_0045797c(cpu);
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.ebx).wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xa8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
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
pub fn f_004580d6(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4580d6); }
 let mut pc: u32 = 0x4580d6;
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
 0x4580d6 => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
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
pub fn f_004580fd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4580fd); }
 let mut pc: u32 = 0x4580fd;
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
 0x4580fd => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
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
pub fn f_00458124(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x458124); }
 let mut pc: u32 = 0x458124;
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
 0x458124 => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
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
pub fn f_00458148(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x458148); }
 let mut pc: u32 = 0x458148;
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
 0x458148 => {
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0xa8u32.wrapping_add(cpu.ebx))); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x458155); f_0045797c(cpu);
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.edx); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xa8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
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
pub fn f_00458186(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x458186); }
 let mut pc: u32 = 0x458186;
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
 0x458186 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xacu32.wrapping_add(cpu.ebx), v); }
  pc = 0x45874a; continue;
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
pub fn f_0045819c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45819c); }
 let mut pc: u32 = 0x45819c;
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
 0x45819c => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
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
pub fn f_004581a7(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4581a7); }
 let mut pc: u32 = 0x4581a7;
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
 0x4581a7 => {
  pc = 0x458735; continue;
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
pub fn f_004581c1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4581c1); }
 let mut pc: u32 = 0x4581c1;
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
 0x4581c1 => {
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = 0x1u32; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(1))) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edi; cpu.w32(0xa8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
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
pub fn f_004581f1(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4581f1); }
 let mut pc: u32 = 0x4581f1;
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
 0x4581f1 => {
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = 0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edi.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 24u32); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.sar32(cpu.ecx, 24u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x45821c); f_004559bc(cpu);
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.inc32(cpu.r32(0xa8u32.wrapping_add(cpu.ebx))); cpu.w32(0xa8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x458237); f_004553d0(cpu);
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 0x1u32); }
  if cpu.zf { pc = 0x458248; continue; }
  pc = 0x45823d; continue;
 }
 0x45823d => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
 }
 0x458248 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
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
pub fn f_00458258(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x458258); }
 let mut pc: u32 = 0x458258;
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
 0x458258 => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x28u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x2cu32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xa4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1))) as i8 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xa8u32.wrapping_add(cpu.ebx), v); }
  pc = 0x45874a; continue;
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
pub fn f_004582b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4582b0); }
 let mut pc: u32 = 0x4582b0;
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
 0x4582b0 => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x5c28a8u32); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.edx.wrapping_mul(1))) as i8 as i32 as u32; cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xa8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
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
pub fn f_004582f2(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4582f2); }
 let mut pc: u32 = 0x4582f2;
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
 0x4582f2 => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.edx.wrapping_mul(1))) as i8 as i32 as u32; cpu.esi = v; }
  { let v: u32 = cpu.esi.wrapping_add(cpu.edi); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xa8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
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
pub fn f_00458337(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x458337); }
 let mut pc: u32 = 0x458337;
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
 0x458337 => {
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c28a8u32); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u8 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edi); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.eax, 24u32); cpu.eax = v; }
  { let v: u32 = cpu.sar32(cpu.eax, 24u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x24u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edi.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xa8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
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
pub fn f_0045837e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45837e); }
 let mut pc: u32 = 0x45837e;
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
 0x45837e => {
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(1))) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edi); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edi.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xa8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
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
pub fn f_004583c3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4583c3); }
 let mut pc: u32 = 0x4583c3;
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
 0x4583c3 => {
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = 0x1u32; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.r8(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(1))) as i8 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x24u32.wrapping_add(cpu.ebx).wrapping_add(cpu.esi.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xa8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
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
pub fn f_004583fc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4583fc); }
 let mut pc: u32 = 0x4583fc;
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
 0x4583fc => {
  pc = 0x458735; continue;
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
pub fn f_00458419(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x458419); }
 let mut pc: u32 = 0x458419;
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
 0x458419 => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45844e; continue; }
  pc = 0x458434; continue;
 }
 0x458434 => {
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xa8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
 }
 0x45844e => {
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0xa8u32.wrapping_add(cpu.ebx))); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x45845b); f_00457948(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xa8u32.wrapping_add(cpu.ebx), v); }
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
pub fn f_0045846c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45846c); }
 let mut pc: u32 = 0x45846c;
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
 0x45846c => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4584a1; continue; }
  pc = 0x458487; continue;
 }
 0x458487 => {
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x2u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xa8u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
 }
 0x4584a1 => {
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0xa8u32.wrapping_add(cpu.ebx))); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x4584ae); f_00457948(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xa8u32.wrapping_add(cpu.ebx), v); }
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
pub fn f_004584bf(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4584bf); }
 let mut pc: u32 = 0x4584bf;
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
 0x4584bf => {
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0xa8u32.wrapping_add(cpu.ebx))); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x4584cc); f_00457948(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xa8u32.wrapping_add(cpu.ebx), v); }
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
pub fn f_004584dd(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4584dd); }
 let mut pc: u32 = 0x4584dd;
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
 0x4584dd => {
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0xa8u32.wrapping_add(cpu.ebx))); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x4584ea); f_00457948(cpu);
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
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
pub fn f_00458512(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x458512); }
 let mut pc: u32 = 0x458512;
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
 0x458512 => {
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0xa8u32.wrapping_add(cpu.ebx))); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x45851f); f_00457948(cpu);
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = 0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.esi.wrapping_mul(4)); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x458539); f_004559bc(cpu);
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x2u32); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xa8u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x45855d); f_004553d0(cpu);
  { cpu.sub32(cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)), 0x1u32); }
  if cpu.zf { pc = 0x45856e; continue; }
  pc = 0x458563; continue;
 }
 0x458563 => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  pc = 0x45874a; continue;
 }
 0x45856e => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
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
pub fn f_0045857e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45857e); }
 let mut pc: u32 = 0x45857e;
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
 0x45857e => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x24u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x28u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x2u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x2cu32.wrapping_add(cpu.ebx).wrapping_add(cpu.ecx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xa4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  cpu.push(0x4585ca); f_00457948(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xa8u32.wrapping_add(cpu.ebx), v); }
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
pub fn f_004585db(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4585db); }
 let mut pc: u32 = 0x4585db;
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
 0x4585db => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.ecx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x5c28a8u32); cpu.esi = v; }
  cpu.push(0x458605); f_00457948(cpu);
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(4)), v); }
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
pub fn f_00458622(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x458622); }
 let mut pc: u32 = 0x458622;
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
 0x458622 => {
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.ecx = v; }
  { let v: u32 = 0xffffffffu32; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ecx.wrapping_mul(4))); cpu.esi = v; }
  cpu.push(0x458646); f_00457948(cpu);
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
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
pub fn f_0045866c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45866c); }
 let mut pc: u32 = 0x45866c;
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
 0x45866c => {
  { let v: u32 = cpu.r32(0xa8u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c28a8u32); cpu.esi = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  cpu.push(0x45867f); f_00457948(cpu);
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(4))); cpu.esi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.edx); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x24u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(4)), v); }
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
pub fn f_004586b3(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4586b3); }
 let mut pc: u32 = 0x4586b3;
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
 0x4586b3 => {
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0xa8u32.wrapping_add(cpu.ebx))); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x4586c0); f_00457948(cpu);
  { let v: u32 = cpu.r32(0xa4u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.ebx)); cpu.esi = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x20u32.wrapping_add(cpu.ebx).wrapping_add(cpu.edx.wrapping_mul(4))); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xa0u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x24u32.wrapping_add(cpu.ebx).wrapping_add(cpu.esi.wrapping_mul(4)), v); }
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
pub fn f_004586fa(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4586fa); }
 let mut pc: u32 = 0x4586fa;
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
 0x4586fa => {
  { let v: u32 = cpu.edx.wrapping_add(cpu.r32(0xa8u32.wrapping_add(cpu.ebx))); cpu.edx = v; }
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
pub fn f_004588a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4588a0); }
 let mut pc: u32 = 0x4588a0;
 loop { match pc {
 0x4588a0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.eax), v); }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004588b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4588b0); }
 let mut pc: u32 = 0x4588b0;
 loop { match pc {
 0x4588b0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x4588ba); f_0044ef00(cpu);
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5c28acu32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  pc = 0x4588c4; continue;
 }
 0x4588c4 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4588cd; continue; }
  pc = 0x4588c8; continue;
 }
 0x4588c8 => {
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
  pc = 0x4588cd; continue;
 }
 0x4588cd => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  pc = 0x4588d1; continue;
 }
 0x4588d1 => {
  { cpu.sub32(cpu.eax, cpu.r32(0xb4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(8)))); }
  if cpu.zf { pc = 0x4588ec; continue; }
  pc = 0x4588da; continue;
 }
 0x4588da => {
  { cpu.sub32(cpu.eax, cpu.r32(0xb8u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(8)))); }
  if cpu.zf { pc = 0x4588ec; continue; }
  pc = 0x4588e3; continue;
 }
 0x4588e3 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x18u32); cpu.edx = v; }
  { cpu.sub32(cpu.ebx, 0x48u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x4588d1; continue; }
  pc = 0x4588ec; continue;
 }
 0x4588ec => {
  { cpu.sub32(cpu.ebx, 0x48u32); }
  if cpu.zf { pc = 0x4588f4; continue; }
  pc = 0x4588f1; continue;
 }
 0x4588f1 => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  cpu.poll(); pc = 0x4588c4; continue;
 }
 0x4588f4 => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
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
pub fn f_00458904(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x458904); }
 let mut pc: u32 = 0x458904;
 loop { match pc {
 0x458904 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x28u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x458916); f_0045c584(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x458962; continue; }
  pc = 0x45891a; continue;
 }
 0x45891a => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47d846u32; cpu.edx = v; }
  { let v = 0x896u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47d82bu32; cpu.push(v); }
  cpu.push(0x458932); f_00442884(cpu);
  { let v: u32 = 0x47d846u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x896u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47d858u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x458950); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x458962); f_0043e9ec(cpu);
  pc = 0x458962; continue;
 }
 0x458962 => {
  cpu.push(0x458967); f_0045c584(cpu);
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if !cpu.zf { pc = 0x4589b6; continue; }
  pc = 0x45896e; continue;
 }
 0x45896e => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47d846u32; cpu.edx = v; }
  { let v = 0x897u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47d82bu32; cpu.push(v); }
  cpu.push(0x458986); f_00442884(cpu);
  { let v: u32 = 0x47d846u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x897u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47d858u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x4589a4); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x4589b6); f_0043e9ec(cpu);
  pc = 0x4589b6; continue;
 }
 0x4589b6 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x5c28acu32); cpu.ebx = v; }
  pc = 0x4589be; continue;
 }
 0x4589be => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4589d0; continue; }
  pc = 0x4589c5; continue;
 }
 0x4589c5 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  cpu.push(0x4589cc); f_0045c584(cpu);
  { cpu.sub32(cpu.edi, cpu.eax); }
  if cpu.zf { pc = 0x4589dc; continue; }
  pc = 0x4589d0; continue;
 }
 0x4589d0 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0xc0u32); cpu.ebx = v; }
  { cpu.sub32(cpu.esi, 0x48u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x4589be; continue; }
  pc = 0x4589dc; continue;
 }
 0x4589dc => {
  { cpu.sub32(cpu.esi, 0x48u32); }
  if (cpu.sf == cpu.of) { pc = 0x458b5e; continue; }
  pc = 0x4589e5; continue;
 }
 0x4589e5 => {
  { let v: u32 = 0xc0u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = 0x1u32.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.edx, 0x48u32); }
  if (cpu.sf != cpu.of) { pc = 0x458a03; continue; }
  pc = 0x4589f6; continue;
 }
 0x4589f6 => {
  { let v: u32 = cpu.r32(0x5c28acu32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x458a50; continue;
 }
 0x458a03 => {
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  pc = 0x458a0b; continue;
 }
 0x458a0b => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x458a1d; continue; }
  pc = 0x458a12; continue;
 }
 0x458a12 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  cpu.push(0x458a19); f_0045c584(cpu);
  { cpu.sub32(cpu.edi, cpu.eax); }
  if cpu.zf { pc = 0x458a36; continue; }
  pc = 0x458a1d; continue;
 }
 0x458a1d => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0xc0u32); cpu.ebx = v; }
  { cpu.sub32(cpu.esi, 0x48u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x458a0b; continue; }
  pc = 0x458a29; continue;
 }
 0x458a29 => {
  { let v: u32 = cpu.r32(0x5c28acu32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x458a50; continue;
 }
 0x458a36 => {
  { let v: u32 = 0x47dacdu32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x458a48); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0x5c28acu32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x458a50; continue;
 }
 0x458a50 => {
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  pc = 0x458a5f; continue;
 }
 0x458a5f => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x458a6a; continue; }
  pc = 0x458a66; continue;
 }
 0x458a66 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.ebx))); }
  if cpu.zf { pc = 0x458a82; continue; }
  pc = 0x458a6a; continue;
 }
 0x458a6a => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(0xc0u32); cpu.ebx = v; }
  { cpu.sub32(cpu.edx, 0x48u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x458a5f; continue; }
  pc = 0x458a76; continue;
 }
 0x458a76 => {
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  pc = 0x458a8c; continue;
 }
 0x458a82 => {
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  pc = 0x458a8c; continue;
 }
 0x458a8c => {
  { cpu.sub32(cpu.ecx, 0x48u32); }
  if (cpu.sf == cpu.of) { pc = 0x458b44; continue; }
  pc = 0x458a95; continue;
 }
 0x458a95 => {
  { let v: u32 = 0xc0u32.wrapping_add(cpu.esi); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.ecx, 0x48u32); }
  if (cpu.sf == cpu.of) { pc = 0x458ae5; continue; }
  pc = 0x458aab; continue;
 }
 0x458aab => {
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x458ab7; continue;
 }
 0x458ab7 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x458ac2; continue; }
  pc = 0x458abe; continue;
 }
 0x458abe => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if cpu.zf { pc = 0x458ad3; continue; }
  pc = 0x458ac2; continue;
 }
 0x458ac2 => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xc0u32); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, 0x48u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x458ab7; continue; }
  pc = 0x458ace; continue;
 }
 0x458ace => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  pc = 0x458ae5; continue;
 }
 0x458ad3 => {
  { let v: u32 = 0x47dafau32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = 0x1cu32; cpu.eax = v; }
  cpu.push(0x458ae5); f_0043e9ec(cpu);
  pc = 0x458ae5; continue;
 }
 0x458ae5 => {
  cpu.push(0x458aea); f_004588b0(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xb8u32.wrapping_add(cpu.esi), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xb4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xbcu32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x458b03); f_0045c584(cpu);
  cpu.push(0x458b08); f_0045c664(cpu);
  { let v: u32 = cpu.r32(0xbcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x458b2d; continue; }
  pc = 0x458b12; continue;
 }
 0x458b12 => {
  cpu.push(0x458b17); f_0045c584(cpu);
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x458b21); f_0045c598(cpu);
  { let v: u32 = cpu.r32(0xbcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { cpu.poll(); pc = 0x458b12; continue; }
  pc = 0x458b2b; continue;
 }
 0x458b2b => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  pc = 0x458b2d; continue;
 }
 0x458b2d => {
  { cpu.sub32(cpu.edx, 0x1u32); }
  { let v: u32 = 0x0u32; cpu.eax = v; }
  { let v: u8 = (cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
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
 0x458b44 => {
  { let v: u32 = 0x47dae6u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x458b56); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  cpu.poll(); pc = 0x458a95; continue;
 }
 0x458b5e => {
  { let v: u32 = 0x47dab9u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x458b6d); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x4589e5; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00458b74(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x458b74); }
 let mut pc: u32 = 0x458b74;
 loop { match pc {
 0x458b74 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xbcu32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x458ba0; continue; }
  pc = 0x458b85; continue;
 }
 0x458b85 => {
  cpu.push(0x458b8a); f_0045c584(cpu);
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x458b94); f_0045c598(cpu);
  { let v: u32 = cpu.r32(0xbcu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { cpu.poll(); pc = 0x458b85; continue; }
  pc = 0x458b9e; continue;
 }
 0x458b9e => {
  { let v: u32 = cpu.eax; cpu.edx = v; }
  pc = 0x458ba0; continue;
 }
 0x458ba0 => {
  { cpu.sub32(cpu.edx, 0x1u32); }
  { let v: u32 = 0x0u32; cpu.eax = v; }
  { let v: u8 = (cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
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
pub fn f_00458bb8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x458bb8); }
 let mut pc: u32 = 0x458bb8;
 loop { match pc {
 0x458bb8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x5c28acu32); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  pc = 0x458bd7; continue;
 }
 0x458bd7 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 2u32); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.shl32(cpu.edi, 3u32); cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.ebx, 6u32); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.edi.wrapping_mul(8))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x458c60; continue; }
  pc = 0x458bf6; continue;
 }
 0x458bf6 => {
  { let v: u32 = cpu.r32(0x5bb8a4u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xa0u32.wrapping_add(cpu.esi).wrapping_add(cpu.edi.wrapping_mul(8))); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x458c59; continue; }
  pc = 0x458c07; continue;
 }
 0x458c07 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47d846u32; cpu.edx = v; }
  { let v = 0x8f5u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47d82bu32; cpu.push(v); }
  cpu.push(0x458c1f); f_00442884(cpu);
  { let v: u32 = 0x47d846u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x8f5u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47d858u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x458c3d); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x458c4f); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0x5c28acu32); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(1))); cpu.eax = v; }
  pc = 0x458c59; continue;
 }
 0x458c59 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x458c60; continue;
 }
 0x458c60 => {
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x458c9f; continue; }
  pc = 0x458c64; continue;
 }
 0x458c64 => {
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.esi).wrapping_add(cpu.edi.wrapping_mul(8))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x458c9f; continue; }
  pc = 0x458c6f; continue;
 }
 0x458c6f => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esi); cpu.ebx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x458c76; continue;
 }
 0x458c76 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(8))); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x458c8d; continue; }
  pc = 0x458c7d; continue;
 }
 0x458c7d => {
  { let v: u32 = cpu.r32(0xb8u32.wrapping_add(cpu.esi).wrapping_add(cpu.edi.wrapping_mul(8))); cpu.edx = v; }
  { cpu.sub32(cpu.r32(0xb4u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(8))), cpu.edx); }
  if cpu.zf { pc = 0x458c96; continue; }
  pc = 0x458c8d; continue;
 }
 0x458c8d => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x18u32); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, 0x48u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x458c76; continue; }
  pc = 0x458c96; continue;
 }
 0x458c96 => {
  { cpu.sub32(cpu.ecx, 0x48u32); }
  if (cpu.sf == cpu.of) { pc = 0x458e00; continue; }
  pc = 0x458c9f; continue;
 }
 0x458c9f => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.eax, 0x48u32); }
  if (cpu.sf == cpu.of) { pc = 0x458cbb; continue; }
  pc = 0x458cab; continue;
 }
 0x458cab => {
  { let v: u32 = cpu.r32(0x5c28acu32); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x4u32); cpu.edx = v; }
  cpu.poll(); pc = 0x458bd7; continue;
 }
 0x458cbb => {
  { let v: u32 = cpu.r32(0x5bb8a0u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x458d0f; continue; }
  pc = 0x458cc7; continue;
 }
 0x458cc7 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47d846u32; cpu.edx = v; }
  { let v = 0x90au32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47d82bu32; cpu.push(v); }
  cpu.push(0x458cdf); f_00442884(cpu);
  { let v: u32 = 0x47d846u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x90au32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47d858u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x458cfd); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x458d0f); f_0043e9ec(cpu);
  pc = 0x458d0f; continue;
 }
 0x458d0f => {
  { cpu.sub32(cpu.r32(0x5c28b0u32), 0x0u32); }
  if (cpu.sf != cpu.of) { pc = 0x458d25; continue; }
  pc = 0x458d18; continue;
 }
 0x458d18 => {
  { let v: u32 = cpu.r32(0x5c28acu32); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  pc = 0x458d78; continue;
 }
 0x458d25 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47d846u32; cpu.edx = v; }
  { let v = 0x90bu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47d82bu32; cpu.push(v); }
  cpu.push(0x458d3d); f_00442884(cpu);
  { let v: u32 = 0x47d846u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x90bu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47d858u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x458d5b); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x458d6d); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0x5c28acu32); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  pc = 0x458d78; continue;
 }
 0x458d78 => {
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x458d7d; continue;
 }
 0x458d7d => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 2u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.edi); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.edi = v; }
  { let v: u32 = cpu.shl32(cpu.edi, 3u32); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edi.wrapping_mul(8))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x458dca; continue; }
  pc = 0x458d93; continue;
 }
 0x458d93 => {
  { let v: u32 = cpu.r32(0xb4u32.wrapping_add(cpu.esi).wrapping_add(cpu.edi.wrapping_mul(8))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x458dca; continue; }
  pc = 0x458d9e; continue;
 }
 0x458d9e => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x4u32.wrapping_add(cpu.esi); cpu.ebx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  pc = 0x458da5; continue;
 }
 0x458da5 => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.eax.wrapping_mul(8))); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x458dbc; continue; }
  pc = 0x458dac; continue;
 }
 0x458dac => {
  { let v: u32 = cpu.r32(0xb4u32.wrapping_add(cpu.esi).wrapping_add(cpu.edi.wrapping_mul(8))); cpu.edx = v; }
  { cpu.sub32(cpu.r32(0xb8u32.wrapping_add(cpu.esi).wrapping_add(cpu.eax.wrapping_mul(8))), cpu.edx); }
  if cpu.zf { pc = 0x458dc5; continue; }
  pc = 0x458dbc; continue;
 }
 0x458dbc => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x18u32); cpu.eax = v; }
  { cpu.sub32(cpu.ecx, 0x48u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x458da5; continue; }
  pc = 0x458dc5; continue;
 }
 0x458dc5 => {
  { cpu.sub32(cpu.ecx, 0x48u32); }
  if (cpu.sf == cpu.of) { pc = 0x458def; continue; }
  pc = 0x458dca; continue;
 }
 0x458dca => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.eax, 0x48u32); }
  if (cpu.sf == cpu.of) { pc = 0x458de3; continue; }
  pc = 0x458dd6; continue;
 }
 0x458dd6 => {
  { let v: u32 = cpu.r32(0x5c28acu32); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0x4u32); cpu.eax = v; }
  cpu.poll(); pc = 0x458d7d; continue;
 }
 0x458de3 => {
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
 0x458def => {
  { let v: u32 = 0x47db2bu32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x458dfe); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x458dca; continue;
 }
 0x458e00 => {
  { let v: u32 = 0x47db13u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x458e0f); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x458c9f; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00458e20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x458e20); }
 let mut pc: u32 = 0x458e20;
 loop { match pc {
 0x458e20 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x458e30); f_00440f70(cpu);
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebx.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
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
pub fn f_00458e44(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x458e44); }
 let mut pc: u32 = 0x458e44;
 loop { match pc {
 0x458e44 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  pc = 0x458e57; continue;
 }
 0x458e57 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x5c28e0u32.wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, cpu.esi); }
  if !cpu.zf { pc = 0x458e6e; continue; }
  pc = 0x458e65; continue;
 }
 0x458e65 => {
  { cpu.sub32(cpu.edx, cpu.r32(0x5c28e4u32.wrapping_add(cpu.ebx.wrapping_mul(4)))); }
  if cpu.zf { pc = 0x458e98; continue; }
  pc = 0x458e6e; continue;
 }
 0x458e6e => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x458e7c; continue; }
  pc = 0x458e72; continue;
 }
 0x458e72 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x5u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x458e57; continue; }
  pc = 0x458e78; continue;
 }
 0x458e78 => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x458e9a; continue;
 }
 0x458e7c => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0x5c28e8u32.wrapping_add(cpu.ebx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.esi; cpu.w32(0x5c28e0u32.wrapping_add(cpu.ebx.wrapping_mul(4)), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x5c28e4u32.wrapping_add(cpu.ebx.wrapping_mul(4)), v); }
  pc = 0x458e9a; continue;
 }
 0x458e98 => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
  pc = 0x458e9a; continue;
 }
 0x458e9a => {
  { cpu.sub32(cpu.edi, 0x5u32); }
  if !cpu.zf { pc = 0x458eb0; continue; }
  pc = 0x458e9f; continue;
 }
 0x458e9f => {
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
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
 0x458eb0 => {
  { let v: u32 = cpu.inc32(cpu.r32(0x5c28ccu32.wrapping_add(cpu.edi.wrapping_mul(4)))); cpu.w32(0x5c28ccu32.wrapping_add(cpu.edi.wrapping_mul(4)), v); }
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
pub fn f_00458ec8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x458ec8); }
 let mut pc: u32 = 0x458ec8;
 loop { match pc {
 0x458ec8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x5c28e0u32; cpu.edi = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x3cu32; cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.stos(4, true); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x458eea; continue; }
  pc = 0x458ee8; continue;
 }
 0x458ee8 => {
  { cpu.stos(1, true); }
  pc = 0x458eea; continue;
 }
 0x458eea => {
  { let v: u32 = cpu.pop(); cpu.eax = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c28c8u32, v); }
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
pub fn f_00458f00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x458f00); }
 let mut pc: u32 = 0x458f00;
 loop { match pc {
 0x458f00 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  pc = 0x458f07; continue;
 }
 0x458f07 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ecx.wrapping_mul(2)); cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.r32(0x5c28e0u32.wrapping_add(cpu.ebx.wrapping_mul(4)))); }
  if !cpu.zf { pc = 0x458f1c; continue; }
  pc = 0x458f13; continue;
 }
 0x458f13 => {
  { cpu.sub32(cpu.edx, cpu.r32(0x5c28e4u32.wrapping_add(cpu.ebx.wrapping_mul(4)))); }
  if cpu.zf { pc = 0x458f24; continue; }
  pc = 0x458f1c; continue;
 }
 0x458f1c => {
  { let v: u32 = cpu.inc32(cpu.ecx); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x5u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x458f07; continue; }
  pc = 0x458f22; continue;
 }
 0x458f22 => {
  pc = 0x458f2f; continue;
 }
 0x458f24 => {
  { let v: u32 = 0x0u32; cpu.w32(0x5c28e0u32.wrapping_add(cpu.ebx.wrapping_mul(4)), v); }
  pc = 0x458f2f; continue;
 }
 0x458f2f => {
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
pub fn f_00458f3c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x458f3c); }
 let mut pc: u32 = 0x458f3c;
 loop { match pc {
 0x458f3c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x458f49; continue;
 }
 0x458f49 => {
  { let v: u32 = cpu.r32(0x5c28e0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x458f54); f_004415f8(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x458f5e; continue; }
  pc = 0x458f58; continue;
 }
 0x458f58 => {
  { let v: u32 = cpu.esi; cpu.w32(0x5c28e0u32.wrapping_add(cpu.ebx), v); }
  pc = 0x458f5e; continue;
 }
 0x458f5e => {
  { let v: u32 = cpu.ebx.wrapping_add(0xcu32); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x3cu32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x458f49; continue; }
  pc = 0x458f66; continue;
 }
 0x458f66 => {
  { let v: u32 = 0x5c28e0u32; cpu.esi = v; }
  { let v: u32 = 0x3cu32; cpu.ecx = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x458f7f; continue; }
  pc = 0x458f7d; continue;
 }
 0x458f7d => {
  { cpu.movs(1, true); }
  pc = 0x458f7f; continue;
 }
 0x458f7f => {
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
pub fn f_00458f8c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x458f8c); }
 let mut pc: u32 = 0x458f8c;
 loop { match pc {
 0x458f8c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x5c28e0u32; cpu.edi = v; }
  { let v: u32 = 0x3cu32; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ecx; cpu.push(v); }
  { let v: u32 = cpu.shr32(cpu.ecx, 2u32); cpu.ecx = v; }
  { cpu.movs(4, true); }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.and32(cpu.ecx, 0x3u32); cpu.ecx = v; }
  if cpu.zf { pc = 0x458fae; continue; }
  pc = 0x458fac; continue;
 }
 0x458fac => {
  { cpu.movs(1, true); }
  pc = 0x458fae; continue;
 }
 0x458fae => {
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
pub fn f_00458fbc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x458fbc); }
 let mut pc: u32 = 0x458fbc;
 loop { match pc {
 0x458fbc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x458fc6); f_0045c584(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.edx.wrapping_mul(2)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5c28e8u32.wrapping_add(cpu.edx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x5c28e0u32.wrapping_add(cpu.edx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c28e4u32.wrapping_add(cpu.edx.wrapping_mul(4))); cpu.edx = v; }
  cpu.push(0x458ff9); f_0045906c(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x459000); f_0045c3cc(cpu);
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
pub fn f_0045900c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45900c); }
 let mut pc: u32 = 0x45900c;
 loop { match pc {
 0x45900c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x5c28c8u32); cpu.eax = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c28c8u32, v); }
  if !cpu.zf { pc = 0x459062; continue; }
  pc = 0x459024; continue;
 }
 0x459024 => {
  { let v: u32 = 0x0u32; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x45902b; continue;
 }
 0x45902b => {
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.eax.wrapping_mul(2)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5c28e0u32.wrapping_add(cpu.edx.wrapping_mul(4))); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x459059; continue; }
  pc = 0x45903b; continue;
 }
 0x45903b => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x458fbcu32; cpu.edx = v; }
  { let v: u32 = 0x80e0u32; cpu.eax = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = 0x4u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x459057); f_0045c310(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  pc = 0x459059; continue;
 }
 0x459059 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.eax, 0x5u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x45902b; continue; }
  pc = 0x459062; continue;
 }
 0x459062 => {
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
pub fn f_0045906c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45906c); }
 let mut pc: u32 = 0x45906c;
 loop { match pc {
 0x45906c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x30u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8) ^ (cpu.ebx as u8); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if !cpu.zf { pc = 0x4590a1; continue; }
  pc = 0x45909a; continue;
 }
 0x45909a => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4590b9; continue;
 }
 0x4590a1 => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32.wrapping_add(cpu.esi); cpu.edx = v; }
  cpu.push(0x4590ac); f_00458e20(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  cpu.push(0x4590b3); f_00440f70(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4590b9; continue;
 }
 0x4590b9 => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x4590c6); f_00458e44(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if cpu.zf { pc = 0x45937e; continue; }
  pc = 0x4590d1; continue;
 }
 0x4590d1 => {
  { let v: u32 = cpu.r32(0x5c28ccu32.wrapping_add(cpu.esi.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  pc = 0x4590e1; continue;
 }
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
 0x45937e => {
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
pub fn f_0045916b(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45916b); }
 let mut pc: u32 = 0x45916b;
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
 0x45916b => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45925d; continue; }
  pc = 0x459176; continue;
 }
 0x459176 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x459180); f_00444ea8(cpu);
  pc = 0x45925d; continue;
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
  pc = 0x45925d; continue;
 }
 0x45925d => {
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
pub fn f_00459185(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x459185); }
 let mut pc: u32 = 0x459185;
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
 0x459185 => {
  pc = 0x45925d; continue;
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
  pc = 0x45925d; continue;
 }
 0x45925d => {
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
pub fn f_0045918a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45918a); }
 let mut pc: u32 = 0x45918a;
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
 0x45918a => {
  { let v: u32 = cpu.ebx.wrapping_add(0x3u32); cpu.ebx = v; }
  pc = 0x4592c7; continue;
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
pub fn f_00459192(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x459192); }
 let mut pc: u32 = 0x459192;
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
 0x459192 => {
  { let v: u32 = cpu.ebx.wrapping_add(0x2u32); cpu.ebx = v; }
  pc = 0x4592c7; continue;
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
pub fn f_0045919a(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45919a); }
 let mut pc: u32 = 0x45919a;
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
 0x45919a => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  pc = 0x4592c7; continue;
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
pub fn f_004591a0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4591a0); }
 let mut pc: u32 = 0x4591a0;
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
 0x4591a0 => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x0u32); }
  if (cpu.sf == cpu.of) { pc = 0x459364; continue; }
  pc = 0x4591b0; continue;
 }
 0x4591b0 => {
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.add32(cpu.ebx, cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(4)))); cpu.ebx = v; }
  if (cpu.sf == cpu.of) { pc = 0x4592c7; continue; }
  pc = 0x4591bb; continue;
 }
 0x4591bb => {
  pc = 0x459350; continue;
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
 0x459350 => {
  { let v: u32 = 0x47dba2u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45935f); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x4592c7; continue;
 }
 0x459364 => {
  { let v: u32 = 0x47db80u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x459376); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  cpu.poll(); pc = 0x4591b0; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004591c0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4591c0); }
 let mut pc: u32 = 0x4591c0;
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
 0x4591c0 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4591d8; continue; }
  pc = 0x4591c7; continue;
 }
 0x4591c7 => {
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4591d8; continue; }
  pc = 0x4591ce; continue;
 }
 0x4591ce => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x4591d8); f_00444ea8(cpu);
  pc = 0x4591d8; continue;
 }
 0x4591d8 => {
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  pc = 0x45925d; continue;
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
  pc = 0x45925d; continue;
 }
 0x45925d => {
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
pub fn f_0045938c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45938c); }
 let mut pc: u32 = 0x45938c;
 loop { match pc {
 0x45938c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x4593b2; continue; }
  pc = 0x459393; continue;
 }
 0x459393 => {
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if !cpu.zf { pc = 0x4593b2; continue; }
  pc = 0x459397; continue;
 }
 0x459397 => {
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x4593c0; continue; }
  pc = 0x45939f; continue;
 }
 0x45939f => {
  cpu.push(0x4593a4); f_0042af84(cpu);
  cpu.push(0x4593a9); f_0042c84c(cpu);
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4593b2 => {
  cpu.push(0x4593b7); f_0044ad64(cpu);
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x4593c0 => {
  cpu.push(0x4593c5); f_0042c84c(cpu);
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_004593d0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4593d0); }
 let mut pc: u32 = 0x4593d0;
 loop { match pc {
 0x4593d0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x48u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = 0xffffffb8u32.wrapping_add(cpu.ebp); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffb8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ebx as u8) ^ (cpu.ebx as u8); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ecx as u8) ^ (cpu.ecx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffbcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u8 = ((cpu.ebx >> 8) as u8) ^ ((cpu.ebx >> 8) as u8); cpu.ebx = (cpu.ebx & 0xffff00ff) | ((v as u32) << 8); }
  cpu.push(0x45940b); f_00458e20(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  cpu.push(0x459415); f_00440f70(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.edi)), 0xfffffffeu32); }
  if cpu.zf { pc = 0x459955; continue; }
  pc = 0x459421; continue;
 }
 0x459421 => {
  { let v: u32 = cpu.esi; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x45942d); f_0044bb70(cpu);
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x459434); f_0044bb28(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if !cpu.zf { pc = 0x459912; continue; }
  pc = 0x45943f; continue;
 }
 0x45943f => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x459446); f_0044ba8c(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x459456; continue; }
  pc = 0x45944a; continue;
 }
 0x45944a => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x459454); f_0044b908(cpu);
  pc = 0x459468; continue;
 }
 0x459456 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x45945d); f_0044b9f0(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if !cpu.zf { pc = 0x45993f; continue; }
  pc = 0x459468; continue;
 }
 0x459468 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x45946f); f_0044b5fc(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if !cpu.zf { pc = 0x45948e; continue; }
  pc = 0x459476; continue;
 }
 0x459476 => {
  { let v: u8 = (cpu.ecx as u8) ^ (cpu.ecx as u8); cpu.ecx = (cpu.ecx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u8 = (cpu.ecx as u8); cpu.w8(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x459485); f_0044b898(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4594a9; continue; }
  pc = 0x459489; continue;
 }
 0x459489 => {
  pc = 0x459933; continue;
 }
 0x45948e => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffb8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u8 = 0x1u8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x4594a9); f_0044b534(cpu);
  pc = 0x4594a9; continue;
 }
 0x4594a9 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x4594b0); f_0044c508(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45951c; continue; }
  pc = 0x4594b8; continue;
 }
 0x4594b8 => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x1u32); }
  if cpu.zf { pc = 0x459513; continue; }
  pc = 0x4594c0; continue;
 }
 0x4594c0 => {
  { cpu.sub32(cpu.eax, 0x81u32); }
  if cpu.zf { pc = 0x459513; continue; }
  pc = 0x4594c8; continue;
 }
 0x4594c8 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47dbdfu32; cpu.edx = v; }
  { let v = 0x1f8u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47dbc4u32; cpu.push(v); }
  cpu.push(0x4594e0); f_00442884(cpu);
  { let v: u32 = 0x47dbdfu32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x1f8u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47dbf0u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x4594fe); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x459510); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  pc = 0x459513; continue;
 }
 0x459513 => {
  { let v: u32 = cpu.eax | 0x80u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.edi), v); }
  pc = 0x45951c; continue;
 }
 0x45951c => {
  { let v: u32 = cpu.edi; cpu.eax = v; }
  cpu.push(0x459523); f_00453ff0(cpu);
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x459530); f_00454080(cpu);
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x459537); f_00453dac(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x459561; continue; }
  pc = 0x45953e; continue;
 }
 0x45953e => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  cpu.push(0x459546); f_00452934(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  cpu.push(0x45954e); f_00449e20(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45955c; continue; }
  pc = 0x459552; continue;
 }
 0x459552 => {
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x459561; continue;
 }
 0x45955c => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x459561; continue;
 }
 0x459561 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x459580); f_0044b690(cpu);
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x459587); f_0044b644(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, 0x1000u32); }
  if cpu.zf { pc = 0x45959d; continue; }
  pc = 0x459595; continue;
 }
 0x459595 => {
  { cpu.and32(cpu.eax, 0x2000u32); }
  if cpu.zf { pc = 0x4595f8; continue; }
  pc = 0x45959d; continue;
 }
 0x45959d => {
  { cpu.and32(cpu.eax, 0x2000u32); }
  if cpu.zf { pc = 0x4595ad; continue; }
  pc = 0x4595a5; continue;
 }
 0x4595a5 => {
  { cpu.and32(cpu.eax, 0x1000u32); }
  if cpu.zf { pc = 0x4595f8; continue; }
  pc = 0x4595ad; continue;
 }
 0x4595ad => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47dbdfu32; cpu.edx = v; }
  { let v = 0x21fu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47dbc4u32; cpu.push(v); }
  cpu.push(0x4595c5); f_00442884(cpu);
  { let v: u32 = 0x47dbdfu32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x21fu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47dbf0u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x4595e3); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x4595f5); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  pc = 0x4595f8; continue;
 }
 0x4595f8 => {
  { let v: u32 = cpu.and32(cpu.eax, 0x1000u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  if !cpu.zf { pc = 0x45963f; continue; }
  pc = 0x459607; continue;
 }
 0x459607 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if cpu.zf { pc = 0x45961c; continue; }
  pc = 0x459612; continue;
 }
 0x459612 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  pc = 0x45967e; continue;
 }
 0x45961c => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0xffffffffu32); }
  if !cpu.zf { pc = 0x45967e; continue; }
  pc = 0x45962a; continue;
 }
 0x45962a => {
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffb8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffbcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  pc = 0x45967e; continue;
 }
 0x45963f => {
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, 0xffffffffu32); }
  if cpu.zf { pc = 0x45964e; continue; }
  pc = 0x459647; continue;
 }
 0x459647 => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  pc = 0x459658; continue;
 }
 0x45964e => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax)); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0xffffffffu32); }
  if cpu.zf { pc = 0x459669; continue; }
  pc = 0x459658; continue;
 }
 0x459658 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x45965f); f_0044bdb8(cpu);
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  pc = 0x45967e; continue;
 }
 0x459669 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0xffffffbcu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xffffffb8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x459676); f_0044be14(cpu);
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  pc = 0x45967e; continue;
 }
 0x45967e => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx.wrapping_add(cpu.eax); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  cpu.push(0x459694); f_004543ec(cpu);
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x459745; continue; }
  pc = 0x45969f; continue;
 }
 0x45969f => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x459708; continue; }
  pc = 0x4596ab; continue;
 }
 0x4596ab => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4596cd; continue; }
  pc = 0x4596b2; continue;
 }
 0x4596b2 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x4596bf); f_0045938c(cpu);
  { let v: u32 = cpu.r32(0x5c28c4u32); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x459736; continue; }
  pc = 0x4596cd; continue;
 }
 0x4596cd => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x4596da); f_0045938c(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x5c28c4u32, v); }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  cpu.push(0x4596e7); f_004548ec(cpu);
  { let v: u32 = cpu.r32(0x5c28c4u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 10u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edx; cpu.w32(0x5c28c0u32, v); }
  if cpu.zf { pc = 0x459736; continue; }
  pc = 0x4596ff; continue;
 }
 0x4596ff => {
  { let v: u32 = cpu.r32(0x5c28c0u32).wrapping_add(0x64u32); cpu.w32(0x5c28c0u32, v); }
  pc = 0x459736; continue;
 }
 0x459708 => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c28c4u32, v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x459717); f_004548ec(cpu);
  { let v: u32 = cpu.r32(0x5c28c4u32); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 10u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  { let v: u32 = cpu.edx; cpu.w32(0x5c28c0u32, v); }
  if cpu.zf { pc = 0x459736; continue; }
  pc = 0x45972f; continue;
 }
 0x45972f => {
  { let v: u32 = cpu.r32(0x5c28c0u32).wrapping_add(0x64u32); cpu.w32(0x5c28c0u32, v); }
  pc = 0x459736; continue;
 }
 0x459736 => {
  { let v: u32 = cpu.r32(0x5c28c0u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  pc = 0x459757; continue;
 }
 0x459745 => {
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x45974f); f_0044bf74(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x459757); f_0045900c(cpu);
  pc = 0x459757; continue;
 }
 0x459757 => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  cpu.push(0x459762); f_004545b0(cpu);
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x45976f); f_0044be94(cpu);
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xffffffc0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  cpu.push(0x459789); f_0044c73c(cpu);
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4597ae; continue; }
  pc = 0x459790; continue;
 }
 0x459790 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x459797); f_0044bc10(cpu);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { pc = 0x4597bb; continue; }
  pc = 0x45979c; continue;
 }
 0x45979c => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x4597a3); f_0044bc5c(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x4597aa); f_0044f91c(cpu);
  { cpu.sub32(cpu.edi, cpu.eax); }
  if cpu.zf { pc = 0x4597bb; continue; }
  pc = 0x4597ae; continue;
 }
 0x4597ae => {
  { let v: u32 = 0xffffffc0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.edx = v; }
  cpu.push(0x4597bb); f_0044c7e0(cpu);
  pc = 0x4597bb; continue;
 }
 0x4597bb => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0xffffffc0u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  cpu.push(0x4597c5); f_0044bca8(cpu);
  pc = 0x4597c5; continue;
 }
 0x4597c5 => {
  { let v: u8 = cpu.r8(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x4597df; continue; }
  pc = 0x4597cc; continue;
 }
 0x4597cc => {
  { let v: u32 = 0xffffffc0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  cpu.push(0x4597d4); f_0044c994(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4597df; continue; }
  pc = 0x4597d8; continue;
 }
 0x4597d8 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x4597df); f_0044bffc(cpu);
  pc = 0x4597df; continue;
 }
 0x4597df => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x4597e6); f_0044c584(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x4597fa; continue; }
  pc = 0x4597ea; continue;
 }
 0x4597ea => {
  { let v: u32 = 0xffffffc0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  cpu.push(0x4597f2); f_0044c790(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x4598be; continue; }
  pc = 0x4597fa; continue;
 }
 0x4597fa => {
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45981c; continue; }
  pc = 0x459801; continue;
 }
 0x459801 => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xffffffbcu32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0xffffffb8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x45980f); f_00454e58(cpu);
  { let v: u32 = cpu.r32(0xffffffbcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffb8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x45981c); f_0044bdb8(cpu);
  pc = 0x45981c; continue;
 }
 0x45981c => {
  { cpu.and8(((cpu.ebx >> 8) as u8), ((cpu.ebx >> 8) as u8)); }
  if !cpu.zf { pc = 0x45983c; continue; }
  pc = 0x459820; continue;
 }
 0x459820 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x459827); f_0044b418(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x459854; continue; }
  pc = 0x45982b; continue;
 }
 0x45982b => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.edx = v; }
  cpu.push(0x459838); f_004545b0(cpu);
  { let v: u8 = 0x1u8; cpu.ebx = (cpu.ebx & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x459854; continue;
 }
 0x45983c => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x459843); f_0044b418(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x459854; continue; }
  pc = 0x459847; continue;
 }
 0x459847 => {
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  cpu.push(0x459852); f_004545b0(cpu);
  { let v: u8 = ((cpu.ebx >> 8) as u8) ^ ((cpu.ebx >> 8) as u8); cpu.ebx = (cpu.ebx & 0xffff00ff) | ((v as u32) << 8); }
  pc = 0x459854; continue;
 }
 0x459854 => {
  cpu.push(0x459859); f_0045c584(cpu);
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x459863); f_0045c598(cpu);
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x45986a); f_0044b644(cpu);
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if !cpu.zf { pc = 0x4598b9; continue; }
  pc = 0x459871; continue;
 }
 0x459871 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x459878); f_0044bc10(cpu);
  { cpu.sub32(cpu.eax, 0x1u32); }
  if !cpu.zf { cpu.poll(); pc = 0x4597c5; continue; }
  pc = 0x459881; continue;
 }
 0x459881 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x459888); f_0044bc5c(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  cpu.push(0x45988f); f_0044f91c(cpu);
  { cpu.sub32(cpu.edi, cpu.eax); }
  if cpu.zf { cpu.poll(); pc = 0x4597c5; continue; }
  pc = 0x459897; continue;
 }
 0x459897 => {
  { let v: u8 = cpu.r8(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { cpu.poll(); pc = 0x4597c5; continue; }
  pc = 0x4598a2; continue;
 }
 0x4598a2 => {
  { let v: u32 = 0xffffffc0u32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.edx = v; }
  cpu.push(0x4598af); f_0044c7e0(cpu);
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  cpu.poll(); pc = 0x4597c5; continue;
 }
 0x4598b9 => {
  { let v: u8 = 0x1u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u8 = (cpu.eax as u8); cpu.w8(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  pc = 0x4598be; continue;
 }
 0x4598be => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x4598d4); f_0044b778(cpu);
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0xffffffc0u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  cpu.push(0x4598de); f_0044bcfc(cpu);
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xffffffe4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  cpu.push(0x4598e9); f_004540fc(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x459906; continue; }
  pc = 0x4598f0; continue;
 }
 0x4598f0 => {
  { let v: u8 = cpu.r8(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if cpu.zf { pc = 0x459906; continue; }
  pc = 0x4598f7; continue;
 }
 0x4598f7 => {
  { let v: u8 = cpu.r8(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.eax as u8), (cpu.eax as u8)); }
  if !cpu.zf { pc = 0x459906; continue; }
  pc = 0x4598fe; continue;
 }
 0x4598fe => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  cpu.push(0x459906); f_00452a18(cpu);
  pc = 0x459906; continue;
 }
 0x459906 => {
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
 0x459912 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x459919); f_0044ba8c(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x459927; continue; }
  pc = 0x45991d; continue;
 }
 0x45991d => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x459927); f_0044b908(cpu);
  pc = 0x459927; continue;
 }
 0x459927 => {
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
 0x459933 => {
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
 0x45993f => {
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x459949); f_0044b908(cpu);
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
 0x459955 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.edi)); cpu.edi = v; }
  { let v: u32 = cpu.edi & 0xfffu32; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  cpu.push(0x459976); f_0045906c(cpu);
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
pub fn f_00459984(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x459984); }
 let mut pc: u32 = 0x459984;
 loop { match pc {
 0x459984 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x459991); f_0045c584(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.esp.wrapping_add(0xffffffe8u32); cpu.esp = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r16(0x46u32.wrapping_add(cpu.ebx)) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r16(0x42u32.wrapping_add(cpu.ebx)) as i16 as i32 as u32; cpu.ecx = v; }
  { cpu.sub32(cpu.edx, 0x1u32); }
  { let v: u8 = (cpu.zf) as u8; cpu.eax = (cpu.eax & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x14u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r16(0x44u32.wrapping_add(cpu.ebx)) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.r16(0x3cu32.wrapping_add(cpu.ebx)) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.r16(0x3eu32.wrapping_add(cpu.ebx)) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r16(0x40u32.wrapping_add(cpu.ebx)) as i16 as i32 as u32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x10u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x4cu32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x48u32.wrapping_add(cpu.ebx)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  cpu.push(0x4599e3); f_004593d0(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x4599ea); f_0045c3cc(cpu);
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
pub fn f_004599f4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x4599f4); }
 let mut pc: u32 = 0x4599f4;
 loop { match pc {
 0x4599f4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx)); cpu.eax = v; }
  cpu.push(0x459a02); f_00440f70(cpu);
  { cpu.sub32(cpu.r32(0x8u32.wrapping_add(cpu.eax)), 0xfffffffeu32); }
  if cpu.zf { pc = 0x459a12; continue; }
  pc = 0x459a08; continue;
 }
 0x459a08 => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  cpu.push(0x459a12); f_0044bad8(cpu);
  pc = 0x459a12; continue;
 }
 0x459a12 => {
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
pub fn f_00459a1c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x459a1c); }
 let mut pc: u32 = 0x459a1c;
 loop { match pc {
 0x459a1c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x20u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  cpu.push(0x459a34); f_00440f70(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x459af2; continue; }
  pc = 0x459a3e; continue;
 }
 0x459a3e => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x459ae6; continue; }
  pc = 0x459a49; continue;
 }
 0x459a49 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xffffffe6u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = 0x18u32; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.ecx; cpu.div32(v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xffffffeau32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xffffffeeu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  if (cpu.sf != cpu.of) { pc = 0x459ab8; continue; }
  pc = 0x459a85; continue;
 }
 0x459a85 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebx.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edi); cpu.edx = v; }
  cpu.push(0x459a95); f_004599f4(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x459984u32; cpu.edx = v; }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x80e0u32; cpu.eax = v; }
  { let v: u32 = 0x18u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x459ab5); f_0045c310(cpu);
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  if (cpu.sf == cpu.of) { cpu.poll(); pc = 0x459a85; continue; }
  pc = 0x459ab8; continue;
 }
 0x459ab8 => {
  cpu.push(0x459abd); f_0045c584(cpu);
  cpu.push(0x459ac2); f_0045c664(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x459ada; continue; }
  pc = 0x459ac9; continue;
 }
 0x459ac9 => {
  cpu.push(0x459ace); f_0044f91c(cpu);
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if cpu.zf { pc = 0x459ada; continue; }
  pc = 0x459ad5; continue;
 }
 0x459ad5 => {
  cpu.push(0x459ada); f_0045c9fc(cpu);
  pc = 0x459ada; continue;
 }
 0x459ada => {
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
 0x459ae6 => {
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
 0x459af2 => {
  { let v: u32 = 0x47dc07u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x459b01); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x459a3e; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00459b08(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x459b08); }
 let mut pc: u32 = 0x459b08;
 loop { match pc {
 0x459b08 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x20u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  cpu.push(0x459b20); f_00440f70(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x459c18; continue; }
  pc = 0x459b2a; continue;
 }
 0x459b2a => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x459c0c; continue; }
  pc = 0x459b35; continue;
 }
 0x459b35 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xffffffe6u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.esi; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi)); cpu.ecx = v; }
  { let v: u32 = 0x18u32; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v = cpu.ecx; cpu.div32(v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xffffffeau32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xffffffeeu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.edi)); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  if (cpu.sf != cpu.of) { pc = 0x459ba4; continue; }
  pc = 0x459b71; continue;
 }
 0x459b71 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebx.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.edi); cpu.edx = v; }
  cpu.push(0x459b81); f_004599f4(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x459984u32; cpu.edx = v; }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = 0x80e0u32; cpu.eax = v; }
  { let v: u32 = 0x18u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x459ba1); f_0045c310(cpu);
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  if (cpu.sf == cpu.of) { cpu.poll(); pc = 0x459b71; continue; }
  pc = 0x459ba4; continue;
 }
 0x459ba4 => {
  cpu.push(0x459ba9); f_0045c584(cpu);
  cpu.push(0x459bae); f_0045c664(cpu);
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x459bb5); f_0045d994(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x459bbe); f_0044c044(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x459bc4; continue;
 }
 0x459bc4 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x459bcb); f_0044b5fc(cpu);
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.zf { pc = 0x459c00; continue; }
  pc = 0x459bcf; continue;
 }
 0x459bcf => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x459bd6); f_0044c044(cpu);
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { cpu.sub32(cpu.eax, cpu.edx); }
  if !cpu.zf { pc = 0x459c00; continue; }
  pc = 0x459bdd; continue;
 }
 0x459bdd => {
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x459bea; continue; }
  pc = 0x459be1; continue;
 }
 0x459be1 => {
  cpu.push(0x459be6); f_0044f91c(cpu);
  { cpu.sub32(cpu.edi, cpu.eax); }
  if !cpu.zf { pc = 0x459bfb; continue; }
  pc = 0x459bea; continue;
 }
 0x459bea => {
  cpu.push(0x459bef); f_0045c584(cpu);
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x459bf9); f_0045c598(cpu);
  cpu.poll(); pc = 0x459bc4; continue;
 }
 0x459bfb => {
  cpu.push(0x459c00); f_0045c9fc(cpu);
  pc = 0x459c00; continue;
 }
 0x459c00 => {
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
 0x459c0c => {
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
 0x459c18 => {
  { let v: u32 = 0x47dc2cu32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x459c27); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x459b2a; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00459c2c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x459c2c); }
 let mut pc: u32 = 0x459c2c;
 loop { match pc {
 0x459c2c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x20u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  cpu.push(0x459c46); f_00440f70(cpu);
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  { let v: u16 = (cpu.ecx as u16); cpu.w16(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xffffffe4u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.edi as u16); cpu.w16(0xffffffe6u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = 0x18u32; cpu.eax = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v = cpu.ebx; cpu.div32(v); }
  { let v: u16 = (cpu.eax as u16); cpu.w16(0xffffffeau32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u16 = (cpu.edi as u16); cpu.w16(0xffffffeeu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi)); cpu.ebx = v; }
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  if (cpu.sf != cpu.of) { pc = 0x459cd4; continue; }
  pc = 0x459c89; continue;
 }
 0x459c89 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  pc = 0x459c8c; continue;
 }
 0x459c8c => {
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(8))); cpu.eax = v; }
  cpu.push(0x459c95); f_00440f70(cpu);
  { cpu.sub32(cpu.edi, cpu.r32(0x8u32.wrapping_add(cpu.eax))); }
  if !cpu.zf { pc = 0x459cd1; continue; }
  pc = 0x459c9a; continue;
 }
 0x459c9a => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebx.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u16 = (cpu.ebx as u16); cpu.w16(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x459caf); f_004599f4(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x459984u32; cpu.edx = v; }
  { let v: u32 = 0x80e0u32; cpu.eax = v; }
  { let v: u32 = 0xffffffe0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = 0x18u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x459ccb); f_0045c310(cpu);
  { let v: u32 = cpu.inc32(cpu.r32(0x5c28c8u32)); cpu.w32(0x5c28c8u32, v); }
  pc = 0x459cd1; continue;
 }
 0x459cd1 => {
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  if (cpu.sf == cpu.of) { cpu.poll(); pc = 0x459c8c; continue; }
  pc = 0x459cd4; continue;
 }
 0x459cd4 => {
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
pub fn f_00459ce0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x459ce0); }
 let mut pc: u32 = 0x459ce0;
 loop { match pc {
 0x459ce0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x47dc60u32, v); }
  pc = 0x459cee; continue;
 }
 0x459cee => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x459cf5); f_0045a7bc(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if cpu.zf { pc = 0x459d4f; continue; }
  pc = 0x459cfc; continue;
 }
 0x459cfc => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x459d03); f_0042c548(cpu);
  { cpu.sub32(cpu.eax, 0x5u32); }
  if !cpu.zf { pc = 0x459d4f; continue; }
  pc = 0x459d08; continue;
 }
 0x459d08 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x459d0f); f_0042c2b8(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x459d4f; continue; }
  pc = 0x459d13; continue;
 }
 0x459d13 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x459d1c); f_0042c258(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x459d31); f_0042c2f8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x4u32; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x459d4f); f_0045a020(cpu);
  pc = 0x459d4f; continue;
 }
 0x459d4f => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x100u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x459cee; continue; }
  pc = 0x459d58; continue;
 }
 0x459d58 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x459d5a; continue;
 }
 0x459d5a => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x459d61); f_0045f424(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x459dac; continue; }
  pc = 0x459d69; continue;
 }
 0x459d69 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x459d70); f_0045f508(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { cpu.poll(); pc = 0x459d5a; continue; }
  pc = 0x459d74; continue;
 }
 0x459d74 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x459d7d); f_0045f4b8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x459d92); f_0045f530(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x4u32; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x459daa); f_0045f024(cpu);
  cpu.poll(); pc = 0x459d5a; continue;
 }
 0x459dac => {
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
pub fn f_00459db8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x459db8); }
 let mut pc: u32 = 0x459db8;
 loop { match pc {
 0x459db8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x47dc60u32, v); }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00459dd0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x459dd0); }
 let mut pc: u32 = 0x459dd0;
 loop { match pc {
 0x459dd0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x459ddd); f_00459db8(cpu);
  pc = 0x459ddd; continue;
 }
 0x459ddd => {
  { let v: u32 = 0xfffffffcu32.wrapping_add(cpu.ebp); cpu.eax = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = 0x1u32; cpu.ecx = v; }
  cpu.push(0x459ded); f_0044e414(cpu);
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x459def; continue;
 }
 0x459def => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x459df6); f_0045a7bc(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { cpu.sub32(cpu.esi, 0xffffffffu32); }
  if cpu.zf { pc = 0x459eaa; continue; }
  pc = 0x459e01; continue;
 }
 0x459e01 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x459e08); f_0042c548(cpu);
  { cpu.sub32(cpu.eax, 0x5u32); }
  if !cpu.zf { pc = 0x459eaa; continue; }
  pc = 0x459e11; continue;
 }
 0x459e11 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x459e18); f_0042c2b8(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x459e5d; continue; }
  pc = 0x459e1c; continue;
 }
 0x459e1c => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x459e29); f_0045a2b0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x459eaa; continue; }
  pc = 0x459e31; continue;
 }
 0x459e31 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x459e3d); f_0042c258(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x3u32; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x459e5b); f_0045a020(cpu);
  pc = 0x459eaa; continue;
 }
 0x459e5d => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x459e6a); f_0045a2b0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x459eaa; continue; }
  pc = 0x459e6e; continue;
 }
 0x459e6e => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x459e77); f_0042c258(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x459e8c); f_0042c2f8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = 0x4u32; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x459eaa); f_0045a020(cpu);
  pc = 0x459eaa; continue;
 }
 0x459eaa => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x100u32); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x459def; continue; }
  pc = 0x459eb7; continue;
 }
 0x459eb7 => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x459eb9; continue;
 }
 0x459eb9 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x459ec0); f_0045f424(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  { cpu.and32(cpu.ebx, cpu.ebx); }
  if cpu.zf { pc = 0x459f5a; continue; }
  pc = 0x459ecc; continue;
 }
 0x459ecc => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x459ed3); f_0045f508(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x459f0e; continue; }
  pc = 0x459ed7; continue;
 }
 0x459ed7 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x459ee4); f_0045f5f0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { cpu.poll(); pc = 0x459eb9; continue; }
  pc = 0x459ee8; continue;
 }
 0x459ee8 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x459ef4); f_0045f4b8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x3u32; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x459f0c); f_0045f024(cpu);
  cpu.poll(); pc = 0x459eb9; continue;
 }
 0x459f0e => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x459f1b); f_0045f5f0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { cpu.poll(); pc = 0x459eb9; continue; }
  pc = 0x459f1f; continue;
 }
 0x459f1f => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x459f28); f_0045f4b8(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x459f3d); f_0045f530(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0x4u32; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x459f55); f_0045f024(cpu);
  cpu.poll(); pc = 0x459eb9; continue;
 }
 0x459f5a => {
  cpu.push(0x459f5f); f_0045c584(cpu);
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x459f69); f_0045c598(cpu);
  { let v: u32 = cpu.r32(0x47dc60u32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { cpu.poll(); pc = 0x459f5a; continue; }
  pc = 0x459f72; continue;
 }
 0x459f72 => {
  cpu.poll(); pc = 0x459ddd; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_00459f80(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x459f80); }
 let mut pc: u32 = 0x459f80;
 loop { match pc {
 0x459f80 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  pc = 0x459f8b; continue;
 }
 0x459f8b => {
  { let v: u32 = cpu.r32(0x5c3140u32.wrapping_add(cpu.eax.wrapping_mul(4))); cpu.ecx = v; }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x459f9f; continue; }
  pc = 0x459f96; continue;
 }
 0x459f96 => {
  { cpu.sub32(cpu.ebx, cpu.r32(0x0u32.wrapping_add(cpu.ecx))); }
  if !cpu.zf { pc = 0x459f9f; continue; }
  pc = 0x459f9a; continue;
 }
 0x459f9a => {
  { cpu.sub32(cpu.edx, cpu.r32(0x1cu32.wrapping_add(cpu.ecx))); }
  if cpu.zf { pc = 0x459fb7; continue; }
  pc = 0x459f9f; continue;
 }
 0x459f9f => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x100u32); }
  if (cpu.zf || cpu.sf != cpu.of) { cpu.poll(); pc = 0x459f8b; continue; }
  pc = 0x459fa8; continue;
 }
 0x459fa8 => {
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x459fb7 => {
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
pub fn f_00459fc8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x459fc8); }
 let mut pc: u32 = 0x459fc8;
 loop { match pc {
 0x459fc8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = 0x5u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  cpu.push(0x459fde); f_00459f80(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0xffffffffu32); }
  if !cpu.zf { pc = 0x459ff3; continue; }
  pc = 0x459fe5; continue;
 }
 0x459fe5 => {
  { let v: u32 = 0xbu32; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  cpu.push(0x459ff1); f_00459f80(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  pc = 0x459ff3; continue;
 }
 0x459ff3 => {
  { cpu.sub32(cpu.ecx, 0xffffffffu32); }
  if cpu.zf { pc = 0x45a009; continue; }
  pc = 0x459ff8; continue;
 }
 0x459ff8 => {
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  cpu.push(0x459fff); f_0045a7bc(cpu);
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45a009 => {
  { let v: u32 = 0x47dc7cu32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x45a01b); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  cpu.poll(); pc = 0x459ff8; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045a020(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45a020); }
 let mut pc: u32 = 0x45a020;
 loop { match pc {
 0x45a020 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  cpu.push(0x45a03e); f_0042c79c(cpu);
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff0u32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = 0x3u32; cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x45a066); f_004556b8(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45a0be; continue; }
  pc = 0x45a071; continue;
 }
 0x45a071 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x45adacu32; cpu.edx = v; }
  { let v: u32 = 0x80b0u32; cpu.eax = v; }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = 0x8u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x45a08d); f_0045c310(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  cpu.push(0x45a099); f_004588a0(cpu);
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x45a0b0; continue; }
  pc = 0x45a09d; continue;
 }
 0x45a09d => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x45a0a4); f_00458904(cpu);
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
 0x45a0b0 => {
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
 0x45a0be => {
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
pub fn f_0045a0cc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45a0cc); }
 let mut pc: u32 = 0x45a0cc;
 loop { match pc {
 0x45a0cc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  pc = 0x45a0d8; continue;
 }
 0x45a0d8 => {
  { cpu.sub32(cpu.edx, cpu.r32(0x5c3140u32.wrapping_add(cpu.eax.wrapping_mul(4)))); }
  if cpu.zf { pc = 0x45a0ee; continue; }
  pc = 0x45a0e1; continue;
 }
 0x45a0e1 => {
  { let v: u32 = cpu.inc32(cpu.eax); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x100u32); }
  if (cpu.cf || cpu.zf) { cpu.poll(); pc = 0x45a0d8; continue; }
  pc = 0x45a0ea; continue;
 }
 0x45a0ea => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  pc = 0x45a0f0; continue;
 }
 0x45a0ee => {
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  pc = 0x45a0f0; continue;
 }
 0x45a0f0 => {
  { cpu.sub32(cpu.ecx, 0x100u32); }
  if (cpu.cf || cpu.zf) { pc = 0x45a10d; continue; }
  pc = 0x45a0f8; continue;
 }
 0x45a0f8 => {
  { let v: u32 = 0x47dca1u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x45a10a); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  pc = 0x45a10d; continue;
 }
 0x45a10d => {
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
pub fn f_0045a118(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45a118); }
 let mut pc: u32 = 0x45a118;
 loop { match pc {
 0x45a118 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x38u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u8 = (cpu.ebx as u8) ^ (cpu.ebx as u8); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.r16(0x30u32.wrapping_add(cpu.ecx)) as i16 as i32 as u32; cpu.esi = v; }
  { let v: u8 = (cpu.ebx as u8); cpu.w8(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x45a27f; continue; }
  pc = 0x45a133; continue;
 }
 0x45a133 => {
  { let v: u32 = cpu.r16(0x32u32.wrapping_add(cpu.ecx)) as i16 as i32 as u32; cpu.ebx = v; }
  { cpu.sub32(cpu.eax, cpu.ebx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x45a27f; continue; }
  pc = 0x45a13f; continue;
 }
 0x45a13f => {
  { let v: u32 = cpu.r16(0x2cu32.wrapping_add(cpu.ecx)) as i16 as i32 as u32; cpu.ebx = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  if (cpu.sf != cpu.of) { pc = 0x45a27f; continue; }
  pc = 0x45a14b; continue;
 }
 0x45a14b => {
  { let v: u32 = cpu.r16(0x2eu32.wrapping_add(cpu.ecx)) as i16 as i32 as u32; cpu.ebx = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x45a27f; continue; }
  pc = 0x45a157; continue;
 }
 0x45a157 => {
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = 0x1u32; cpu.edi = v; }
  pc = 0x45a15e; continue;
 }
 0x45a15e => {
  { let v: u32 = cpu.r16(0x44u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ebx.wrapping_mul(2))) as i16 as i32 as u32; cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x45a1a5; continue; }
  pc = 0x45a167; continue;
 }
 0x45a167 => {
  { let v: u32 = cpu.r16(0x4cu32.wrapping_add(cpu.ecx).wrapping_add(cpu.ebx.wrapping_mul(2))) as i16 as i32 as u32; cpu.esi = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x45a1a5; continue; }
  pc = 0x45a170; continue;
 }
 0x45a170 => {
  { let v: u32 = cpu.r16(0x14u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ebx.wrapping_mul(2))) as i16 as i32 as u32; cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.edx, cpu.esi); }
  { let v: u32 = 0x0u32; cpu.ebx = v; }
  { let v: u8 = ((!cpu.zf && cpu.sf == cpu.of)) as u8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = cpu.edx & 0x3u32; cpu.edx = v; }
  { cpu.sub16((cpu.esi as u16), cpu.r16(0x14u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(2)))); }
  { let v: u32 = 0x0u32; cpu.edx = v; }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.ebx, cpu.edx); }
  { let v: u32 = cpu.r32(0xffffffd0u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  if cpu.zf { pc = 0x45a1f0; continue; }
  pc = 0x45a1a5; continue;
 }
 0x45a1a5 => {
  { let v: u32 = cpu.r16(0x34u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ebx.wrapping_mul(2))) as i16 as i32 as u32; cpu.esi = v; }
  { cpu.sub32(cpu.edx, cpu.esi); }
  if (cpu.sf != cpu.of) { pc = 0x45a21d; continue; }
  pc = 0x45a1b2; continue;
 }
 0x45a1b2 => {
  { let v: u32 = cpu.r16(0x3cu32.wrapping_add(cpu.ecx).wrapping_add(cpu.ebx.wrapping_mul(2))) as i16 as i32 as u32; cpu.esi = v; }
  { cpu.sub32(cpu.edx, cpu.esi); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x45a21d; continue; }
  pc = 0x45a1bf; continue;
 }
 0x45a1bf => {
  { let v: u32 = cpu.r16(0xcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.ebx.wrapping_mul(2))) as i16 as i32 as u32; cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffe0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi; cpu.ebx = v; }
  { let v: u32 = cpu.ebx & 0x3u32; cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.eax, cpu.esi); }
  { let v: u32 = 0x0u32; cpu.edx = v; }
  { let v: u8 = ((!cpu.zf && cpu.sf == cpu.of)) as u8; cpu.edx = (cpu.edx & 0xffffff00) | v as u32; }
  { cpu.sub16((cpu.esi as u16), cpu.r16(0xcu32.wrapping_add(cpu.ecx).wrapping_add(cpu.ebx.wrapping_mul(2)))); }
  { let v: u32 = 0x0u32; cpu.ebx = v; }
  { let v: u8 = ((cpu.sf != cpu.of)) as u8; cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  { let v: u32 = cpu.r32(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  if !cpu.zf { pc = 0x45a21d; continue; }
  pc = 0x45a1f0; continue;
 }
 0x45a1f0 => {
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.imul2_32(cpu.esi, cpu.eax); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.edi = v; }
  { let v: u32 = cpu.imul2_32(cpu.edi, cpu.edx); cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.esi = v; }
  { cpu.sub32(cpu.edi, cpu.esi); }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.edi = v; }
  if (cpu.sf != cpu.of) { pc = 0x45a271; continue; }
  pc = 0x45a212; continue;
 }
 0x45a212 => {
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u8 = 0x1u8; cpu.ebx = (cpu.ebx & 0xffff00ff) | ((v as u32) << 8); }
  { let v: u8 = ((cpu.ebx >> 8) as u8); cpu.w8(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  pc = 0x45a21d; continue;
 }
 0x45a21d => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  { cpu.sub32(cpu.ebx, 0x4u32); }
  if cpu.cf { cpu.poll(); pc = 0x45a15e; continue; }
  pc = 0x45a228; continue;
 }
 0x45a228 => {
  { let v: u8 = cpu.r8(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.ebx = (cpu.ebx & 0xffffff00) | v as u32; }
  { cpu.and8((cpu.ebx as u8), (cpu.ebx as u8)); }
  if !cpu.zf { pc = 0x45a29e; continue; }
  pc = 0x45a233; continue;
 }
 0x45a233 => {
  { let v: u32 = 0x8u32.wrapping_add(cpu.ecx); cpu.ebx = v; }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffccu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  pc = 0x45a23d; continue;
 }
 0x45a23d => {
  { let v: u32 = cpu.r16(0xcu32.wrapping_add(cpu.ecx)) as i16 as i32 as u32; cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.sf == cpu.of) { pc = 0x45a246; continue; }
  pc = 0x45a245; continue;
 }
 0x45a245 => {
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  pc = 0x45a246; continue;
 }
 0x45a246 => {
  { let v: u32 = cpu.r16(0x14u32.wrapping_add(cpu.ecx)) as i16 as i32 as u32; cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.edx); }
  if (cpu.sf == cpu.of) { pc = 0x45a24f; continue; }
  pc = 0x45a24e; continue;
 }
 0x45a24e => {
  { let v: u32 = cpu.inc32(cpu.edi); cpu.edi = v; }
  pc = 0x45a24f; continue;
 }
 0x45a24f => {
  { let v: u32 = cpu.ecx.wrapping_add(0x2u32); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xffffffccu32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  if (!cpu.cf && !cpu.zf) { cpu.poll(); pc = 0x45a23d; continue; }
  pc = 0x45a259; continue;
 }
 0x45a259 => {
  { cpu.sub32(cpu.edi, 0x2u32); }
  if !cpu.zf { pc = 0x45a263; continue; }
  pc = 0x45a25e; continue;
 }
 0x45a25e => {
  { cpu.sub32(cpu.esi, 0x2u32); }
  if cpu.zf { pc = 0x45a28d; continue; }
  pc = 0x45a263; continue;
 }
 0x45a263 => {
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
 0x45a271 => {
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
 0x45a27f => {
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
 0x45a28d => {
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
 0x45a29e => {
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
pub fn f_0045a2b0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45a2b0); }
 let mut pc: u32 = 0x45a2b0;
 loop { match pc {
 0x45a2b0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x5c313cu32); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { cpu.sub32(cpu.ebx, cpu.esi); }
  if (cpu.cf || cpu.zf) { pc = 0x45a2d6; continue; }
  pc = 0x45a2ca; continue;
 }
 0x45a2ca => {
  { cpu.sub32(cpu.ebx, 0x100u32); }
  if !cpu.zf { pc = 0x45a341; continue; }
  pc = 0x45a2d6; continue;
 }
 0x45a2d6 => {
  { let v: u32 = cpu.r32(0x5c3140u32.wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.esi = v; }
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x45a37f; continue; }
  pc = 0x45a2e5; continue;
 }
 0x45a2e5 => {
  { let v: u32 = cpu.r16(0x5c2940u32.wrapping_add(cpu.ebx.wrapping_mul(8))) as i16 as i32 as u32; cpu.edx = v; }
  { let v: u32 = cpu.r16(0x5c2942u32.wrapping_add(cpu.ebx.wrapping_mul(8))) as i16 as i32 as u32; cpu.eax = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.edx); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x5c2938u32); cpu.edx = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.edi = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  cpu.push(0x45a30b); f_00440f70(cpu);
  { let v: u32 = cpu.r32(0x5c3140u32.wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebx)); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.ebx, 7u32); cpu.ebx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ecx.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.ecx = v; }
  { let v: u32 = cpu.ecx & 0xfu32; cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x2u32); }
  if !cpu.zf { pc = 0x45a35b; continue; }
  pc = 0x45a329; continue;
 }
 0x45a329 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  cpu.push(0x45a335); f_0045a118(cpu);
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
 0x45a341 => {
  { let v: u32 = 0x47dcc3u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x45a353); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  cpu.poll(); pc = 0x45a2d6; continue;
 }
 0x45a35b => {
  { let v: u32 = cpu.r32(0x34u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.eax = v; }
  { let v: u32 = 0xfffffff4u32.wrapping_add(cpu.ebp); cpu.edx = v; }
  { let v: u32 = cpu.eax & 0xfu32; cpu.eax = v; }
  { let v: u32 = 0xfffffff0u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  cpu.push(0x45a36d); f_0045d898(cpu);
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.eax); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi.wrapping_add(cpu.eax); cpu.edi = v; }
  cpu.poll(); pc = 0x45a329; continue;
 }
 0x45a37f => {
  { let v: u32 = 0x47dce3u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x45a391); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  cpu.poll(); pc = 0x45a2e5; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045a39c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45a39c); }
 let mut pc: u32 = 0x45a39c;
 loop { match pc {
 0x45a39c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  pc = 0x45a3ae; continue;
 }
 0x45a3ae => {
  { let v: u32 = cpu.r32(0x5c3140u32.wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45a3ce; continue; }
  pc = 0x45a3b9; continue;
 }
 0x45a3b9 => {
  { cpu.sub32(cpu.esi, cpu.r32(0x0u32.wrapping_add(cpu.eax))); }
  if !cpu.zf { pc = 0x45a3ce; continue; }
  pc = 0x45a3bd; continue;
 }
 0x45a3bd => {
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  cpu.push(0x45a3ca); f_0045a2b0(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45a3e7; continue; }
  pc = 0x45a3ce; continue;
 }
 0x45a3ce => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x100u32); }
  if (cpu.zf || cpu.sf != cpu.of) { cpu.poll(); pc = 0x45a3ae; continue; }
  pc = 0x45a3d7; continue;
 }
 0x45a3d7 => {
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45a3e7 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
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
pub fn f_0045a3f4(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45a3f4); }
 let mut pc: u32 = 0x45a3f4;
 loop { match pc {
 0x45a3f4 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x48u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0xffffffb8u32.wrapping_add(cpu.ebp); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.w32(0xffffffdcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  { let v: u32 = 0x6u32; cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.edx = v; }
  cpu.push(0x45a416); f_0045a39c(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0xffffffffu32); }
  if cpu.zf { pc = 0x45a54c; continue; }
  pc = 0x45a421; continue;
 }
 0x45a421 => {
  { cpu.sub32(cpu.ebx, cpu.r32(0x5c313cu32)); }
  if (!cpu.cf && !cpu.zf) { pc = 0x45a538; continue; }
  pc = 0x45a42d; continue;
 }
 0x45a42d => {
  { let v: u32 = cpu.r32(0x5c2938u32); cpu.eax = v; }
  cpu.push(0x45a437); f_00440f70(cpu);
  { let v: u32 = cpu.eax; cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x5c3140u32.wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.ecx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.eax)); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edi, 7u32); cpu.edi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.edx.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = cpu.ebx.wrapping_add(cpu.edx); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x58u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(1))); cpu.edi = v; }
  { cpu.and32(cpu.edi, cpu.edi); }
  if cpu.zf { pc = 0x45a522; continue; }
  pc = 0x45a45b; continue;
 }
 0x45a45b => {
  { let v: u32 = cpu.r16(0x2eu32.wrapping_add(cpu.eax)) as i16 as i32 as u32; cpu.edi = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if (cpu.sf == cpu.of) { pc = 0x45a470; continue; }
  pc = 0x45a463; continue;
 }
 0x45a463 => {
  { let v: u32 = cpu.r16(0x2cu32.wrapping_add(cpu.eax)) as i16 as i32 as u32; cpu.eax = v; }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (!cpu.zf && cpu.sf == cpu.of) { pc = 0x45a488; continue; }
  pc = 0x45a46b; continue;
 }
 0x45a46b => {
  { let v: u32 = cpu.r32(0x58u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  pc = 0x45a473; continue;
 }
 0x45a470 => {
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.ebx)); cpu.edx = v; }
  pc = 0x45a473; continue;
 }
 0x45a473 => {
  { let v: u32 = cpu.edx; cpu.w32(0x5c2930u32, v); }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  {  }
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
 0x45a488 => {
  { let v: u32 = cpu.edi; cpu.ebx = v; }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.edi; cpu.w32(0xffffffc8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.edi.wrapping_sub(cpu.ebx); cpu.edi = v; }
  { let v = (cpu.r32(0xffffffc8u32.wrapping_add(cpu.ebp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.edi.wrapping_add(cpu.esi); cpu.edi = v; }
  { let v = cpu.st(0); cpu.wf80(0xffffffecu32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.edi; cpu.w32(0xffffffc8u32.wrapping_add(cpu.ebp), v); }
  { let v = (cpu.r32(0xffffffc8u32.wrapping_add(cpu.ebp)) as i32 as f64); cpu.fpush(v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.fpush(std::f64::consts::LN_2); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(1) * cpu.st(0).log2(); cpu.fpop(); cpu.set_st(0, v); }
  { let v = cpu.rf80(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(0); cpu.wf80(0xffffffe0u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { cpu.fpush(std::f64::consts::LN_2); }
  { let a = cpu.st(0); let b = cpu.st(1); cpu.set_st(0, b); cpu.set_st(1, a); }
  { let v = cpu.st(1) * cpu.st(0).log2(); cpu.fpop(); cpu.set_st(0, v); }
  { let v = cpu.rf80(0xffffffe0u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v: u32 = cpu.r32(0xffffffdcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v = cpu.st(0); cpu.wf64(0xffffffb8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.st(0); cpu.wf64(0xffffffc0u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { let v = cpu.rf64(0xffffffc0u32.wrapping_add(cpu.ebp)); cpu.fpush(v); }
  { let v = cpu.rf64(0x0u32.wrapping_add(cpu.eax)) / cpu.st(0); cpu.set_st(0, v); }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x58u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(1))); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(1))); cpu.ebx = v; }
  { let v: u32 = cpu.eax.wrapping_sub(cpu.ebx); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffc8u32.wrapping_add(cpu.ebp), v); }
  { let v = (cpu.r32(0xffffffc8u32.wrapping_add(cpu.ebp)) as i32 as f64); cpu.fpush(v); }
  { let v = (cpu.r32(0x54u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(1))) as i32 as f64); cpu.fpush(v); }
  { let a = cpu.st(0); let b = cpu.st(2); cpu.set_st(0, b); cpu.set_st(2, a); }
  { let v = cpu.rf64(0x47dc70u32) - cpu.st(0); cpu.set_st(0, v); }
  { let v = cpu.st(1) * cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.st(1) + cpu.st(0); cpu.set_st(1, v); cpu.fpop(); }
  { let v = cpu.fpu_control; cpu.w16(0xffffffd8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffd8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.eax | 0xc00u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xffffffd0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0xffffffd4u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.fpu_control = cpu.r16(0xffffffd0u32.wrapping_add(cpu.ebp)); }
  { let v = cpu.fi32(cpu.st(0)); cpu.w32(0xffffffc8u32.wrapping_add(cpu.ebp), v); cpu.fpop(); }
  { cpu.fpu_control = cpu.r16(0xffffffd8u32.wrapping_add(cpu.ebp)); }
  { let v: u32 = cpu.r32(0xffffffc8u32.wrapping_add(cpu.ebp)); cpu.edx = v; }
  cpu.poll(); pc = 0x45a473; continue;
 }
 0x45a522 => {
  { let v: u32 = cpu.r32(0x54u32.wrapping_add(cpu.edx).wrapping_add(cpu.ecx.wrapping_mul(1))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c2930u32, v); }
  {  }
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
 0x45a538 => {
  { let v: u32 = 0x47dd06u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45a547); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x45a42d; continue;
 }
 0x45a54c => {
  { let v: u32 = cpu.r32(0x5c2930u32); cpu.eax = v; }
  {  }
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
pub fn f_0045a560(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45a560); }
 let mut pc: u32 = 0x45a560;
 loop { match pc {
 0x45a560 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff4u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0xffffffffu32); }
  if cpu.zf { pc = 0x45a667; continue; }
  pc = 0x45a578; continue;
 }
 0x45a578 => {
  { cpu.sub32(cpu.ebx, cpu.r32(0x5c313cu32)); }
  if (!cpu.cf && !cpu.zf) { pc = 0x45a653; continue; }
  pc = 0x45a584; continue;
 }
 0x45a584 => {
  { let v: u32 = cpu.r32(0x5c2938u32); cpu.eax = v; }
  cpu.push(0x45a58e); f_00440f70(cpu);
  { let v: u32 = cpu.r32(0x5c3140u32.wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 7u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(8)); cpu.edx = v; }
  { let v: u32 = cpu.edi.wrapping_add(cpu.edx); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.esi = v; }
  { cpu.sub32(cpu.esi, cpu.ecx); }
  if cpu.zf { pc = 0x45a643; continue; }
  pc = 0x45a5b7; continue;
 }
 0x45a5b7 => {
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { cpu.sub32(cpu.esi, cpu.eax); }
  if (cpu.sf != cpu.of) { pc = 0x45a61f; continue; }
  pc = 0x45a5c8; continue;
 }
 0x45a5c8 => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.esi; cpu.edi = v; }
  { let v: u32 = cpu.r16(0x2eu32.wrapping_add(cpu.eax)) as i16 as i32 as u32; cpu.ebx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ecx); cpu.edx = v; }
  { let v: u32 = cpu.ebx; cpu.ecx = v; }
  { let v: u32 = cpu.r16(0x2cu32.wrapping_add(cpu.eax)) as i16 as i32 as u32; cpu.ebx = v; }
  { let v: u32 = cpu.ecx.wrapping_sub(cpu.ebx); cpu.ecx = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.esi); cpu.edx = v; }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.ecx = v; }
  { cpu.edx = ((cpu.eax as i32) >> 31) as u32; }
  { let v = cpu.ecx; cpu.idiv32(v); }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.edi; cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xfffffff4u32.wrapping_add(cpu.ebp)); cpu.ebx = v; }
  pc = 0x45a5f7; continue;
 }
 0x45a5f7 => {
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { cpu.sub32(cpu.ebx, cpu.edx); }
  if (cpu.sf != cpu.of) { pc = 0x45a60f; continue; }
  pc = 0x45a5fd; continue;
 }
 0x45a5fd => {
  { let v: u32 = cpu.dec32(cpu.eax); cpu.eax = v; }
  if !cpu.zf { cpu.poll(); pc = 0x45a5f7; continue; }
  pc = 0x45a600; continue;
 }
 0x45a600 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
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
 0x45a60f => {
  { let v: u32 = cpu.eax; cpu.edi = v; }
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
 0x45a61f => {
  { let v: u32 = 0x47dd48u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45a62e); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0x68u32.wrapping_add(cpu.edi)); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x5c3140u32.wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.edi)); cpu.esi = v; }
  cpu.poll(); pc = 0x45a5c8; continue;
 }
 0x45a643 => {
  { let v: u32 = cpu.r32(0x64u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.eax = v; }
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
 0x45a653 => {
  { let v: u32 = 0x47dd27u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45a662); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x45a584; continue;
 }
 0x45a667 => {
  { let v: u32 = 0xau32; cpu.eax = v; }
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
pub fn f_0045a678(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45a678); }
 let mut pc: u32 = 0x45a678;
 loop { match pc {
 0x45a678 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffffcu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x5c313cu32); cpu.edi = v; }
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.edx; cpu.ebx = v; }
  { cpu.sub32(cpu.esi, cpu.edi); }
  if (!cpu.cf && !cpu.zf) { pc = 0x45a717; continue; }
  pc = 0x45a697; continue;
 }
 0x45a697 => {
  { let v: u32 = cpu.r32(0x5c3140u32.wrapping_add(cpu.esi.wrapping_mul(4))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45a706; continue; }
  pc = 0x45a6a6; continue;
 }
 0x45a6a6 => {
  { cpu.sub32(cpu.r32(0x0u32.wrapping_add(cpu.eax)), 0x3u32); }
  if !cpu.zf { pc = 0x45a706; continue; }
  pc = 0x45a6af; continue;
 }
 0x45a6af => {
  { cpu.sub32(cpu.r32(0x4u32.wrapping_add(cpu.eax)), 0x1u32); }
  if !cpu.zf { pc = 0x45a706; continue; }
  pc = 0x45a6b9; continue;
 }
 0x45a6b9 => {
  { let v: u32 = cpu.r32(0x5c2938u32); cpu.eax = v; }
  cpu.push(0x45a6c3); f_00440f70(cpu);
  { let v: u32 = cpu.r32(0x5c3140u32.wrapping_add(cpu.esi.wrapping_mul(4))); cpu.esi = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.esi = v; }
  { let v: u32 = cpu.esi; cpu.ecx = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 7u32); cpu.esi = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ecx.wrapping_mul(8)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x7cu32.wrapping_add(cpu.esi).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x78u32.wrapping_add(cpu.esi).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(cpu.edx); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x74u32.wrapping_add(cpu.esi).wrapping_add(cpu.edx.wrapping_mul(1))); cpu.esi = v; }
  { let v: u32 = cpu.edx.wrapping_add(cpu.ecx); cpu.edx = v; }
  { cpu.sub32(cpu.ebx, cpu.esi); }
  if !cpu.zf { pc = 0x45a6ec; continue; }
  pc = 0x45a6eb; continue;
 }
 0x45a6eb => {
  { let v: u32 = cpu.dec32(cpu.ebx); cpu.ebx = v; }
  pc = 0x45a6ec; continue;
 }
 0x45a6ec => {
  { let v: u32 = cpu.r32(0xfffffffcu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ecx), v); }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x4u32.wrapping_add(cpu.ecx), v); }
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
 0x45a706 => {
  { let v: u32 = 0x47dd92u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45a715); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x45a6b9; continue;
 }
 0x45a717 => {
  { let v: u32 = 0x47dd71u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45a726); f_0043e9ec(cpu);
  cpu.poll(); pc = 0x45a697; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045a72c(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45a72c); }
 let mut pc: u32 = 0x45a72c;
 loop { match pc {
 0x45a72c => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { cpu.sub32(cpu.eax, 0xffffffffu32); }
  if !cpu.zf { pc = 0x45a73b; continue; }
  pc = 0x45a736; continue;
 }
 0x45a736 => {
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
  pc = 0x45a73b; continue;
 }
 0x45a73b => {
  { let v: u32 = 0x1u32.wrapping_add(cpu.eax); cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x5c313cu32); cpu.edx = v; }
  { cpu.sub32(cpu.ebx, cpu.edx); }
  if !cpu.cf { pc = 0x45a79f; continue; }
  pc = 0x45a74c; continue;
 }
 0x45a74c => {
  { let v: u32 = cpu.r32(0x5c3140u32.wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx)); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x5u32); }
  if cpu.zf { pc = 0x45a75f; continue; }
  pc = 0x45a75a; continue;
 }
 0x45a75a => {
  { cpu.sub32(cpu.eax, 0xbu32); }
  if !cpu.zf { pc = 0x45a79a; continue; }
  pc = 0x45a75f; continue;
 }
 0x45a75f => {
  { let v: u32 = cpu.r32(0x5c2938u32); cpu.eax = v; }
  cpu.push(0x45a769); f_00440f70(cpu);
  { let v: u32 = cpu.r32(0x5c3140u32.wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.ecx = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ecx)); cpu.ecx = v; }
  { let v: u32 = cpu.ecx; cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.ecx, 7u32); cpu.ecx = v; }
  { let v: u32 = 0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(8)); cpu.edx = v; }
  { cpu.sub32(cpu.r32(0x30u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1))), 0xffffffffu32); }
  if cpu.zf { pc = 0x45a7af; continue; }
  pc = 0x45a782; continue;
 }
 0x45a782 => {
  { let v: u32 = cpu.r32(0x30u32.wrapping_add(cpu.edx).wrapping_add(cpu.eax.wrapping_mul(1))); cpu.esi = v; }
  { let v: u32 = 0x2fu32; cpu.eax = v; }
  cpu.push(0x45a790); f_0045e708(cpu);
  { cpu.sub32(cpu.esi, cpu.eax); }
  if cpu.zf { pc = 0x45a7af; continue; }
  pc = 0x45a794; continue;
 }
 0x45a794 => {
  { let v: u32 = cpu.r32(0x5c313cu32); cpu.edx = v; }
  pc = 0x45a79a; continue;
 }
 0x45a79a => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.edx); }
  if cpu.cf { cpu.poll(); pc = 0x45a74c; continue; }
  pc = 0x45a79f; continue;
 }
 0x45a79f => {
  { let v: u32 = 0xffffffffu32; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45a7af => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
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
pub fn f_0045a7bc(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45a7bc); }
 let mut pc: u32 = 0x45a7bc;
 loop { match pc {
 0x45a7bc => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x0u32); }
  if (cpu.sf != cpu.of) { pc = 0x45a7d0; continue; }
  pc = 0x45a7c8; continue;
 }
 0x45a7c8 => {
  { cpu.sub32(cpu.ebx, 0x100u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x45a818; continue; }
  pc = 0x45a7d0; continue;
 }
 0x45a7d0 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47ddd7u32; cpu.edx = v; }
  { let v = 0x22eu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47ddbcu32; cpu.push(v); }
  cpu.push(0x45a7e8); f_00442884(cpu);
  { let v: u32 = 0x47ddd7u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x22eu32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47ddecu32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x45a806); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45a818); f_0043e9ec(cpu);
  pc = 0x45a818; continue;
 }
 0x45a818 => {
  { let v: u32 = cpu.r32(0x5c3140u32.wrapping_add(cpu.ebx.wrapping_mul(4))); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45a831; continue; }
  pc = 0x45a823; continue;
 }
 0x45a823 => {
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  pc = 0x45a825; continue;
 }
 0x45a825 => {
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45a831 => {
  { let v: u32 = 0xffffffffu32; cpu.edx = v; }
  cpu.poll(); pc = 0x45a825; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045a840(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45a840); }
 let mut pc: u32 = 0x45a840;
 loop { match pc {
 0x45a840 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x45a84a); f_0045c584(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x45a854); f_0045572c(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x45a85f); f_004588a0(cpu);
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  cpu.push(0x45a86b); f_004579b8(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x45a872); f_0045c3cc(cpu);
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
pub fn f_0045a880(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45a880); }
 let mut pc: u32 = 0x45a880;
 loop { match pc {
 0x45a880 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x45a88a); f_0045c584(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x38u32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  cpu.push(0x45a896); f_004579b8(cpu);
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x45a89d); f_0045c3cc(cpu);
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
pub fn f_0045a8a8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45a8a8); }
 let mut pc: u32 = 0x45a8a8;
 loop { match pc {
 0x45a8a8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5c355cu32); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  cpu.push(0x45a8bf); f_00440f70(cpu);
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x5c3558u32); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x45a902; continue; }
  pc = 0x45a8cc; continue;
 }
 0x45a8cc => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  pc = 0x45a8d2; continue;
 }
 0x45a8d2 => {
  { cpu.sub32(cpu.edx, cpu.r32(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(8)))); }
  if cpu.zf { pc = 0x45a8df; continue; }
  pc = 0x45a8d8; continue;
 }
 0x45a8d8 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x45a8d2; continue; }
  pc = 0x45a8dd; continue;
 }
 0x45a8dd => {
  pc = 0x45a902; continue;
 }
 0x45a8df => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x8100u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = 0x45a840u32; cpu.edx = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = 0x4u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x45a8fc); f_0045c310(cpu);
  { let v: u32 = cpu.r32(0x5c3558u32); cpu.ecx = v; }
  pc = 0x45a902; continue;
 }
 0x45a902 => {
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x45a915; continue; }
  pc = 0x45a906; continue;
 }
 0x45a906 => {
  { let v: u32 = 0x47de10u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45a915); f_0043e9ec(cpu);
  pc = 0x45a915; continue;
 }
 0x45a915 => {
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
pub fn f_0045a920(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45a920); }
 let mut pc: u32 = 0x45a920;
 loop { match pc {
 0x45a920 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x5c355cu32); cpu.eax = v; }
  cpu.push(0x45a93c); f_00440f70(cpu);
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x5c3558u32); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x45aa22; continue; }
  pc = 0x45a94d; continue;
 }
 0x45a94d => {
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x45a950; continue;
 }
 0x45a950 => {
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 3u32); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(8))); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.edi); }
  if cpu.zf { pc = 0x45a969; continue; }
  pc = 0x45a95c; continue;
 }
 0x45a95c => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x45a950; continue; }
  pc = 0x45a961; continue;
 }
 0x45a961 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  pc = 0x45aa22; continue;
 }
 0x45a969 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.eax); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x45a9bf; continue; }
  pc = 0x45a974; continue;
 }
 0x45a974 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47de4eu32; cpu.edx = v; }
  { let v = 0x83u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47de33u32; cpu.push(v); }
  cpu.push(0x45a98c); f_00442884(cpu);
  { let v: u32 = 0x47de4eu32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x83u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47de62u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x45a9aa); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45a9bc); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.edx = v; }
  pc = 0x45a9bf; continue;
 }
 0x45a9bf => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff0u32); cpu.esp = v; }
  { let v: u32 = 0xffffffffu32; cpu.esi = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x6u32; cpu.eax = v; }
  cpu.push(0x45a9e8); f_004556b8(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45aa79; continue; }
  pc = 0x45a9f3; continue;
 }
 0x45a9f3 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x8100u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = 0x45a880u32; cpu.edx = v; }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = 0x4u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x45aa10); f_0045c310(cpu);
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  cpu.push(0x45aa1c); f_004588a0(cpu);
  { let v: u32 = cpu.r32(0x5c3558u32); cpu.ecx = v; }
  pc = 0x45aa22; continue;
 }
 0x45aa22 => {
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  if cpu.zf { pc = 0x45aa59; continue; }
  pc = 0x45aa26; continue;
 }
 0x45aa26 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45aa4b; continue; }
  pc = 0x45aa2d; continue;
 }
 0x45aa2d => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x45aa34); f_00458904(cpu);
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
 0x45aa4b => {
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
 0x45aa59 => {
  { let v = 0x98u32; cpu.push(v); }
  { let v = 0x47de79u32; cpu.push(v); }
  cpu.push(0x45aa68); f_00442884(cpu);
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
 0x45aa79 => {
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
pub fn f_0045aa88(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45aa88); }
 let mut pc: u32 = 0x45aa88;
 loop { match pc {
 0x45aa88 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x5c355cu32); cpu.eax = v; }
  cpu.push(0x45aa99); f_00440f70(cpu);
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5c3558u32); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x45aac4; continue; }
  pc = 0x45aaa6; continue;
 }
 0x45aaa6 => {
  { cpu.sub32(cpu.ebx, cpu.r32(0x0u32.wrapping_add(cpu.eax).wrapping_add(cpu.edx.wrapping_mul(8)))); }
  if cpu.zf { pc = 0x45aab2; continue; }
  pc = 0x45aaab; continue;
 }
 0x45aaab => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ecx); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x45aaa6; continue; }
  pc = 0x45aab0; continue;
 }
 0x45aab0 => {
  pc = 0x45aac4; continue;
 }
 0x45aab2 => {
  { let v: u32 = cpu.edx.wrapping_add(0x8100u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.edx = v; }
  cpu.push(0x45aac4); f_0045c858(cpu);
  pc = 0x45aac4; continue;
 }
 0x45aac4 => {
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
pub fn f_0045aad0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45aad0); }
 let mut pc: u32 = 0x45aad0;
 loop { match pc {
 0x45aad0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0x5c3558u32, v); }
  { let v: u32 = cpu.edx; cpu.w32(0x5c355cu32, v); }
  { cpu.and32(cpu.ecx, cpu.ecx); }
  if cpu.zf { pc = 0x45ab39; continue; }
  pc = 0x45aae8; continue;
 }
 0x45aae8 => {
  { let v: u32 = 0x29u32; cpu.eax = v; }
  cpu.push(0x45aaf2); f_0045e708(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45ab39; continue; }
  pc = 0x45aaf6; continue;
 }
 0x45aaf6 => {
  { let v: u32 = cpu.r32(0x5c355cu32); cpu.eax = v; }
  cpu.push(0x45ab00); f_00440f70(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x5c3558u32); cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { cpu.sub32(cpu.eax, 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x45ab39; continue; }
  pc = 0x45ab0e; continue;
 }
 0x45ab0e => {
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(8))); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x45ab34; continue; }
  pc = 0x45ab16; continue;
 }
 0x45ab16 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.esi).wrapping_add(cpu.ebx.wrapping_mul(8))); cpu.eax = v; }
  { let v: u32 = 0x1u32; cpu.edx = v; }
  { let v: u32 = cpu.ecx ^ cpu.ecx; cpu.ecx = v; }
  { let v: u32 = 0x0u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x45ab2f); f_0045a920(cpu);
  { let v: u32 = cpu.r32(0x5c3558u32); cpu.eax = v; }
  pc = 0x45ab34; continue;
 }
 0x45ab34 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.eax); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x45ab0e; continue; }
  pc = 0x45ab39; continue;
 }
 0x45ab39 => {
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
pub fn f_0045ab44(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45ab44); }
 let mut pc: u32 = 0x45ab44;
 loop { match pc {
 0x45ab44 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x8u32); cpu.esp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x5c3554u32); cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x5c3550u32); cpu.ecx = v; }
  { cpu.sub32(cpu.ecx, 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x45ab97; continue; }
  pc = 0x45ab61; continue;
 }
 0x45ab61 => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.esi)); cpu.edx = v; }
  pc = 0x45ab67; continue;
 }
 0x45ab67 => {
  { cpu.sub32(cpu.edx, cpu.r32(0x4u32.wrapping_add(cpu.eax).wrapping_add(cpu.ebx.wrapping_mul(8)))); }
  if cpu.zf { pc = 0x45ab74; continue; }
  pc = 0x45ab6d; continue;
 }
 0x45ab6d => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x45ab67; continue; }
  pc = 0x45ab72; continue;
 }
 0x45ab72 => {
  pc = 0x45ab97; continue;
 }
 0x45ab74 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x8110u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = 0x45a840u32; cpu.edx = v; }
  { let v: u32 = 0xfffffff8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = 0x4u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x45ab91); f_0045c310(cpu);
  { let v: u32 = cpu.r32(0x5c3550u32); cpu.ecx = v; }
  pc = 0x45ab97; continue;
 }
 0x45ab97 => {
  { cpu.sub32(cpu.ebx, cpu.ecx); }
  if (cpu.sf != cpu.of) { pc = 0x45abaa; continue; }
  pc = 0x45ab9b; continue;
 }
 0x45ab9b => {
  { let v: u32 = 0x47de91u32; cpu.edx = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45abaa); f_0043e9ec(cpu);
  pc = 0x45abaa; continue;
 }
 0x45abaa => {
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
pub fn f_0045abb8(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45abb8); }
 let mut pc: u32 = 0x45abb8;
 loop { match pc {
 0x45abb8 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  { let v: u32 = cpu.r32(0x5c3550u32); cpu.eax = v; }
  { cpu.sub32(cpu.eax, 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x45abe4; continue; }
  pc = 0x45abc9; continue;
 }
 0x45abc9 => {
  { let v: u32 = 0x8110u32; cpu.ebx = v; }
  pc = 0x45abce; continue;
 }
 0x45abce => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.edx = v; }
  cpu.push(0x45abda); f_0045c858(cpu);
  { let v: u32 = cpu.inc32(cpu.esi); cpu.esi = v; }
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.esi, cpu.r32(0x5c3550u32)); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x45abce; continue; }
  pc = 0x45abe4; continue;
 }
 0x45abe4 => {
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
pub fn f_0045abf0(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45abf0); }
 let mut pc: u32 = 0x45abf0;
 loop { match pc {
 0x45abf0 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x18u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.ecx; cpu.w32(0xfffffff0u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.r32(0x5c3554u32); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0xffffffecu32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.r32(0x5c3550u32); cpu.edi = v; }
  { cpu.sub32(cpu.edi, 0x0u32); }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x45acec; continue; }
  pc = 0x45ac17; continue;
 }
 0x45ac17 => {
  { let v: u32 = cpu.esi; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  pc = 0x45ac1a; continue;
 }
 0x45ac1a => {
  { let v: u32 = cpu.ebx; cpu.esi = v; }
  { let v: u32 = cpu.shl32(cpu.esi, 3u32); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.ebx.wrapping_mul(8))); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.eax); }
  if cpu.zf { pc = 0x45ac33; continue; }
  pc = 0x45ac26; continue;
 }
 0x45ac26 => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x45ac1a; continue; }
  pc = 0x45ac2b; continue;
 }
 0x45ac2b => {
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.esi = v; }
  pc = 0x45acec; continue;
 }
 0x45ac33 => {
  { let v: u32 = 0x4u32.wrapping_add(cpu.ecx); cpu.edi = v; }
  { let v: u32 = cpu.r32(0x4u32.wrapping_add(cpu.ecx).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if !cpu.zf { pc = 0x45ac89; continue; }
  pc = 0x45ac3e; continue;
 }
 0x45ac3e => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x47de4eu32; cpu.edx = v; }
  { let v = 0x123u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v = 0x47de33u32; cpu.push(v); }
  cpu.push(0x45ac56); f_00442884(cpu);
  { let v: u32 = 0x47de4eu32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v = 0x123u32; cpu.push(v); }
  { let v = cpu.edx; cpu.push(v); }
  { let v: u32 = 0x47de62u32; cpu.eax = v; }
  { let v = cpu.eax; cpu.push(v); }
  { let v = 0x5bdd68u32; cpu.push(v); }
  cpu.push(0x45ac74); f_004648cd(cpu);
  { let v: u32 = 0x5bdd68u32; cpu.edx = v; }
  { let v: u32 = cpu.esp.wrapping_add(0x10u32); cpu.esp = v; }
  { let v: u32 = 0x1bu32; cpu.eax = v; }
  cpu.push(0x45ac86); f_0043e9ec(cpu);
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edi).wrapping_add(cpu.esi.wrapping_mul(1))); cpu.edx = v; }
  pc = 0x45ac89; continue;
 }
 0x45ac89 => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffff0u32); cpu.esp = v; }
  { let v: u32 = 0xffffffffu32; cpu.esi = v; }
  { let v: u32 = cpu.edi ^ cpu.edi; cpu.edi = v; }
  { let v: u32 = cpu.r32(0x8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.esi; cpu.w32(0xcu32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x8u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.edi; cpu.w32(0x4u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0xffffffecu32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  { let v: u32 = 0x7u32; cpu.eax = v; }
  cpu.push(0x45acb2); f_004556b8(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0xffffffe8u32.wrapping_add(cpu.ebp), v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45ad43; continue; }
  pc = 0x45acbd; continue;
 }
 0x45acbd => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = 0x8110u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = 0x45a880u32; cpu.edx = v; }
  { let v: u32 = 0xffffffe8u32.wrapping_add(cpu.ebp); cpu.ecx = v; }
  { let v: u32 = 0x4u32; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  cpu.push(0x45acda); f_0045c310(cpu);
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.r32(0xffffffe8u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { let v: u32 = cpu.edx; cpu.esi = v; }
  cpu.push(0x45ace6); f_004588a0(cpu);
  { let v: u32 = cpu.r32(0x5c3550u32); cpu.edi = v; }
  pc = 0x45acec; continue;
 }
 0x45acec => {
  { cpu.sub32(cpu.ebx, cpu.edi); }
  if cpu.zf { pc = 0x45ad23; continue; }
  pc = 0x45acf0; continue;
 }
 0x45acf0 => {
  { let v: u32 = cpu.r32(0xfffffff0u32.wrapping_add(cpu.ebp)); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45ad15; continue; }
  pc = 0x45acf7; continue;
 }
 0x45acf7 => {
  { let v: u32 = cpu.esi; cpu.eax = v; }
  cpu.push(0x45acfe); f_00458904(cpu);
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
 0x45ad15 => {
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
 0x45ad23 => {
  { let v = 0x138u32; cpu.push(v); }
  { let v = 0x47de79u32; cpu.push(v); }
  cpu.push(0x45ad32); f_00442884(cpu);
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
 0x45ad43 => {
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
pub fn f_0045ad54(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45ad54); }
 let mut pc: u32 = 0x45ad54;
 loop { match pc {
 0x45ad54 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  { let v: u32 = cpu.r32(0x5c3550u32); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x0u32); }
  { let v: u32 = cpu.r32(0x5c3554u32); cpu.ecx = v; }
  if (cpu.zf || cpu.sf != cpu.of) { pc = 0x45ad8a; continue; }
  pc = 0x45ad6c; continue;
 }
 0x45ad6c => {
  { cpu.sub32(cpu.eax, cpu.r32(0x0u32.wrapping_add(cpu.ecx).wrapping_add(cpu.edx.wrapping_mul(8)))); }
  if cpu.zf { pc = 0x45ad78; continue; }
  pc = 0x45ad71; continue;
 }
 0x45ad71 => {
  { let v: u32 = cpu.inc32(cpu.edx); cpu.edx = v; }
  { cpu.sub32(cpu.edx, cpu.ebx); }
  if (cpu.sf != cpu.of) { cpu.poll(); pc = 0x45ad6c; continue; }
  pc = 0x45ad76; continue;
 }
 0x45ad76 => {
  pc = 0x45ad8a; continue;
 }
 0x45ad78 => {
  { let v: u32 = cpu.edx.wrapping_add(0x8110u32); cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.eax = v; }
  { let v: u32 = 0xffffffffu32; cpu.edx = v; }
  cpu.push(0x45ad8a); f_0045c858(cpu);
  pc = 0x45ad8a; continue;
 }
 0x45ad8a => {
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
pub fn f_0045ad94(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45ad94); }
 let mut pc: u32 = 0x45ad94;
 loop { match pc {
 0x45ad94 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x5c3554u32, v); }
  { let v: u32 = cpu.eax; cpu.w32(0x5c3550u32, v); }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045adac(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45adac); }
 let mut pc: u32 = 0x45adac;
 loop { match pc {
 0x45adac => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  cpu.push(0x45adb6); f_0045c584(cpu);
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.sub32(cpu.r32(0x38u32.wrapping_add(cpu.ebx)), 0xcu32); }
  if cpu.zf { pc = 0x45adc2; continue; }
  pc = 0x45adbe; continue;
 }
 0x45adbe => {
  { let v: u32 = cpu.esi ^ cpu.esi; cpu.esi = v; }
  pc = 0x45ade7; continue;
 }
 0x45adc2 => {
  cpu.push(0x45adc7); f_0044e214(cpu);
  { let v: u32 = cpu.eax; cpu.esi = v; }
  { let v: u32 = 0x1u32; cpu.eax = v; }
  cpu.push(0x45add3); f_0043189c(cpu);
  cpu.push(0x45add8); f_00431bcc(cpu);
  { cpu.and32(cpu.eax, cpu.eax); }
  if cpu.zf { pc = 0x45ade7; continue; }
  pc = 0x45addc; continue;
 }
 0x45addc => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = 0xbu32; cpu.edx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x10u32.wrapping_add(cpu.eax), v); }
  pc = 0x45ade7; continue;
 }
 0x45ade7 => {
  { let v: u32 = cpu.r32(0x3cu32.wrapping_add(cpu.ebx)); cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x45adf1); f_004579b8(cpu);
  { cpu.sub32(cpu.r32(0x38u32.wrapping_add(cpu.ebx)), 0xcu32); }
  if !cpu.zf { pc = 0x45ae07; continue; }
  pc = 0x45adf7; continue;
 }
 0x45adf7 => {
  { cpu.and32(cpu.esi, cpu.esi); }
  if cpu.zf { pc = 0x45ae00; continue; }
  pc = 0x45adfb; continue;
 }
 0x45adfb => {
  cpu.push(0x45ae00); f_0044e1bc(cpu);
  pc = 0x45ae00; continue;
 }
 0x45ae00 => {
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  cpu.push(0x45ae07); f_0043189c(cpu);
  pc = 0x45ae07; continue;
 }
 0x45ae07 => {
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x45ae0e); f_0045c3cc(cpu);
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
pub fn f_0045ae20(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45ae20); }
 let mut pc: u32 = 0x45ae20;
 loop { match pc {
 0x45ae20 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  cpu.push(0x45ae2c); f_0045bd9c(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x0u32.wrapping_add(cpu.ebx), v); }
  cpu.push(0x45ae33); f_0044dac4(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x4u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0x8u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  cpu.push(0x45ae3e); f_0044aa20(cpu);
  { let v: u32 = 0x8fcu32.wrapping_add(cpu.ebx); cpu.eax = v; }
  cpu.push(0x45ae49); f_0044c2c4(cpu);
  { let v: u32 = 0x2bcu32.wrapping_add(cpu.ebx); cpu.eax = v; }
  cpu.push(0x45ae54); f_0044c264(cpu);
  { let v: u32 = 0x3cu32.wrapping_add(cpu.ebx); cpu.eax = v; }
  cpu.push(0x45ae5c); f_0044c090(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x38u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0x2u32; cpu.eax = v; }
  { let v: u32 = 0xb7cu32.wrapping_add(cpu.ebx); cpu.edx = v; }
  { let v: u32 = 0xb80u32.wrapping_add(cpu.ebx); cpu.ecx = v; }
  cpu.push(0x45ae75); f_0044cc10(cpu);
  { let v: u32 = 0xb84u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  cpu.push(0x45ae80); f_0045598c(cpu);
  { let v: u32 = 0x4184u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  cpu.push(0x45ae8b); f_0042e51c(cpu);
  cpu.push(0x45ae90); f_0044e240(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x4984u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0x4988u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  { let v: u32 = 0xcu32; cpu.edx = v; }
  cpu.push(0x45aea6); f_00445c84(cpu);
  cpu.push(0x45aeab); f_00445a54(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x4994u32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0x4998u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  cpu.push(0x45aebc); f_0045d618(cpu);
  cpu.push(0x45aec1); f_0045d588(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x4aacu32.wrapping_add(cpu.ebx), v); }
  { let v: u32 = 0x4ab0u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  cpu.push(0x45aed2); f_0045e7c4(cpu);
  { let v: u32 = 0x4b94u32.wrapping_add(cpu.ebx); cpu.eax = v; }
  cpu.push(0x45aedd); f_00458f3c(cpu);
  { let v: u32 = cpu.ebx.wrapping_add(0x4bd0u32); cpu.ebx = v; }
  { let v: u32 = cpu.ebx; cpu.eax = v; }
  cpu.push(0x45aeea); f_0045d868(cpu);
  { let v: u32 = 0x1u32; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8188u32, v); }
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
pub fn f_0045af00(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45af00); }
 let mut pc: u32 = 0x45af00;
 loop { match pc {
 0x45af00 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x5c8188u32); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x5c8184u32); cpu.ebx = v; }
  { cpu.sub32(cpu.esi, 0x1u32); }
  { let v: u32 = cpu.r32(0x5c8180u32); cpu.ecx = v; }
  if !cpu.zf { pc = 0x45af27; continue; }
  pc = 0x45af1c; continue;
 }
 0x45af1c => {
  { let v: u32 = cpu.eax; cpu.ebx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x45af3e; continue; }
  pc = 0x45af22; continue;
 }
 0x45af22 => {
  { let v: u32 = 0xeu32; cpu.ecx = v; }
  pc = 0x45af27; continue;
 }
 0x45af27 => {
  { let v: u32 = cpu.ecx; cpu.w32(0x5c8180u32, v); }
  { let v: u32 = cpu.ebx; cpu.w32(0x5c8184u32, v); }
  { let v: u32 = cpu.pop(); cpu.ebx = v; }
  { let v: u32 = cpu.pop(); cpu.esi = v; }
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45af3e => {
  { let v: u32 = 0x5u32; cpu.ecx = v; }
  cpu.poll(); pc = 0x45af27; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045af48(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45af48); }
 let mut pc: u32 = 0x45af48;
 loop { match pc {
 0x45af48 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.r32(0x5c817cu32); cpu.eax = v; }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45af86; continue; }
  pc = 0x45af54; continue;
 }
 0x45af54 => {
  { let v: u32 = 0x47df1cu32; cpu.eax = v; }
  { let v: u32 = 0x21u32; cpu.edx = v; }
  { let v: u32 = 0x9820u32; cpu.ecx = v; }
  cpu.push(0x45af68); f_00427dd4(cpu);
  { let v: u32 = cpu.eax; cpu.w32(0x5c817cu32, v); }
  { cpu.and32(cpu.eax, cpu.eax); }
  if !cpu.zf { pc = 0x45af7d; continue; }
  pc = 0x45af71; continue;
 }
 0x45af71 => {
  { let v: u32 = 0xdu32; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x45af7d); f_0043e9ec(cpu);
  pc = 0x45af7d; continue;
 }
 0x45af7d => {
  { let v: u32 = cpu.ebp; cpu.esp = v; }
  { let v: u32 = cpu.pop(); cpu.ebp = v; }
  { let v: u32 = cpu.pop(); cpu.ecx = v; }
  { let v: u32 = cpu.add32(cpu.esp, 0x0u32); cpu.esp = v; }
  { let v = cpu.ecx; cpu.push(v); }
  cpu.esp = cpu.esp.wrapping_add(4);  return;
 }
 0x45af86 => {
  { let v: u32 = 0x0u32; cpu.w32(0x5c8178u32, v); }
  cpu.poll(); pc = 0x45af7d; continue;
 }
 _ => { cpu.call(pc); return; }
 } }
}
pub fn f_0045af94(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45af94); }
 let mut pc: u32 = 0x45af94;
 loop { match pc {
 0x45af94 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v: u32 = cpu.esp.wrapping_sub(0x10u32); cpu.esp = v; }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.edi; cpu.push(v); }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = 0x32u32; cpu.eax = v; }
  cpu.push(0x45afa8); f_0045e708(cpu);
  { let v: u32 = cpu.eax; cpu.edi = v; }
  { let v: u32 = 0x32u32; cpu.eax = v; }
  { let v: u32 = cpu.edx ^ cpu.edx; cpu.edx = v; }
  cpu.push(0x45afb6); f_0045e690(cpu);
  { let v: u32 = cpu.r32(0x5c8184u32); cpu.eax = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x8u32); cpu.edx = v; }
  pc = 0x45afc2; continue;
 }
 0x45afc2 => {
  { let v: u32 = 0x0u32.wrapping_add(cpu.ebx).wrapping_add(cpu.ebx.wrapping_mul(2)); cpu.esi = v; }
  { let v: u32 = cpu.r32(0x0u32.wrapping_add(cpu.edx).wrapping_add(cpu.esi.wrapping_mul(8))); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x45b00a; continue; }
  pc = 0x45afcc; continue;
 }
 0x45afcc => {
  { let v: u32 = cpu.esp.wrapping_add(0xfffffffcu32); cpu.esp = v; }
  { let v: u32 = cpu.r32(0x18u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(8))); cpu.edx = v; }
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(8))); cpu.ecx = v; }
  { let v: u32 = cpu.edx; cpu.w32(0x0u32.wrapping_add(cpu.esp), v); }
  { let v: u32 = cpu.r32(0x10u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(8))); cpu.edx = v; }
  { let v: u32 = cpu.r32(0x14u32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(8))); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0xfffffff8u32.wrapping_add(cpu.ebp), v); }
  { let v: u32 = cpu.ecx; cpu.eax = v; }
  { let v: u32 = cpu.r32(0xfffffff8u32.wrapping_add(cpu.ebp)); cpu.ecx = v; }
  cpu.push(0x45afef); f_00462dfc(cpu);
  { let v: u32 = cpu.r32(0x5c8184u32); cpu.eax = v; }
  { let v: u32 = cpu.r32(0x1cu32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(8))); cpu.edx = v; }
  { cpu.and32(cpu.edx, cpu.edx); }
  if cpu.zf { pc = 0x45b00a; continue; }
  pc = 0x45affc; continue;
 }
 0x45affc => {
  { let v: u32 = cpu.r32(0xcu32.wrapping_add(cpu.eax).wrapping_add(cpu.esi.wrapping_mul(8))); cpu.eax = v; }
  cpu.push(0x45b005); f_00453dac(cpu);
  cpu.push(0x45b00a); f_00452934(cpu);
  pc = 0x45b00a; continue;
 }
 0x45b00a => {
  { let v: u32 = cpu.inc32(cpu.ebx); cpu.ebx = v; }
  { cpu.sub32(cpu.ebx, 0x2u32); }
  if (cpu.sf == cpu.of) { pc = 0x45b01c; continue; }
  pc = 0x45b010; continue;
 }
 0x45b010 => {
  { let v: u32 = cpu.r32(0x5c8184u32); cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_add(0x8u32); cpu.edx = v; }
  cpu.poll(); pc = 0x45afc2; continue;
 }
 0x45b01c => {
  { let v: u32 = 0x32u32; cpu.eax = v; }
  { let v: u32 = cpu.edi; cpu.edx = v; }
  cpu.push(0x45b028); f_0045e690(cpu);
  { let v: u32 = cpu.eax ^ cpu.eax; cpu.eax = v; }
  { let v: u32 = cpu.eax; cpu.w32(0x5c8174u32, v); }
  cpu.push(0x45b034); f_0045c584(cpu);
  cpu.push(0x45b039); f_0045c3cc(cpu);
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
pub fn f_0045b048(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45b048); }
 let mut pc: u32 = 0x45b048;
 loop { match pc {
 0x45b048 => {
  { let v = cpu.ebp; cpu.push(v); }
  { let v: u32 = cpu.esp; cpu.ebp = v; }
  { let v = cpu.esi; cpu.push(v); }
  { let v = cpu.ebx; cpu.push(v); }
  { let v: u32 = cpu.r32(0x5c8184u32); cpu.esi = v; }
  { let v: u32 = cpu.ebx ^ cpu.ebx; cpu.ebx = v; }
  { let v: u32 = cpu.esi; cpu.eax = v; }
  { let v: u32 = cpu.eax.wrapping_add(0xb88u32); cpu.eax = v; }
  pc = 0x45b05d; continue;
 }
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
pub fn f_0045b07e(cpu: &mut Cpu) {
 if cpu.profiling { cpu.hit(0x45b07e); }
 let mut pc: u32 = 0x45b07e;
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
 0x45b07e => {
  { let v: u32 = 0x5c3564u32; cpu.eax = v; }
  { cpu.sub32(cpu.eax, cpu.esi); }
  if !cpu.zf { pc = 0x45b11a; continue; }
  pc = 0x45b08b; continue;
 }
 0x45b08b => {
  { let v: u32 = cpu.ebx; cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 2u32); cpu.edx = v; }
  { let v: u32 = cpu.edx.wrapping_sub(cpu.ebx); cpu.edx = v; }
  { let v: u32 = cpu.shl32(cpu.edx, 6u32); cpu.edx = v; }
  { let v: u32 = 0xb84u32.wrapping_add(cpu.esi).wrapping_add(cpu.edx.wrapping_mul(1)); cpu.eax = v; }
  cpu.push(0x45b0a1); f_0045ab44(cpu);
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
