
undefined4 * FUN_6f245cd0(void)

{
  undefined4 *puVar1;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f8c7ad1;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  FUN_6f248530(DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
  puVar1 = (undefined4 *)FUN_6f04d150(0,s___AVCPlayerUnitPointOrderEventDa_6fb85430,0xfffffffe);
  local_8 = 0;
  if (puVar1 != (undefined4 *)0x0) {
    FUN_6f2382e0();
    puVar1[0x13] = 0;
    puVar1[0x12] = 0xffffffff;
    puVar1[0x11] = 0xffffffff;
    puVar1[0x13] = 0;
    *puVar1 = CPlayerUnitPointOrderEventData::vftable;
  }
  ExceptionList = local_10;
  return puVar1;
}

