
void FUN_6f771060(void)

{
  int iVar1;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f934a0b;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  if (DAT_6fbee158 == 0) {
    iVar1 = Ordinal_401(0x22f0,&DAT_6f952094,0xffffffff,0,DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
    local_8 = 0;
    if (iVar1 != 0) {
      DAT_6fbee158 = FUN_6f70be00();
      ExceptionList = local_10;
      return;
    }
    DAT_6fbee158 = 0;
  }
  ExceptionList = local_10;
  return;
}

