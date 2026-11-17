
undefined4 * FUN_6f2471c0(undefined4 param_1)

{
  uint uVar1;
  undefined4 *puVar2;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f8c82e1;
  local_10 = ExceptionList;
  uVar1 = DAT_6fb6a774 ^ (uint)&stack0xfffffffc;
  ExceptionList = &local_10;
  puVar2 = (undefined4 *)
           FUN_6f04d150(param_1,s___AVCPlayerUnitPointOrderEventDa_6fb85430,0xfffffffe);
  local_8 = 0;
  if (puVar2 != (undefined4 *)0x0) {
    FUN_6f2382e0(uVar1);
    puVar2[0x13] = 0;
    puVar2[0x12] = 0xffffffff;
    puVar2[0x11] = 0xffffffff;
    puVar2[0x13] = 0;
    *puVar2 = CPlayerUnitPointOrderEventData::vftable;
  }
  ExceptionList = local_10;
  return puVar2;
}

