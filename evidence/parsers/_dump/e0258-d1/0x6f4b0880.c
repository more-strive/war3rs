
int FUN_6f4b0880(void)

{
  int iVar1;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f8fbfb1;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  FUN_6f4b9e10(DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
  iVar1 = FUN_6f04d150(0,s___AVAcolyteRingSlot___6fb93678,0xfffffffe);
  local_8 = 0;
  if (iVar1 != 0) {
    FUN_6f489c80();
  }
  ExceptionList = local_10;
  return iVar1;
}

