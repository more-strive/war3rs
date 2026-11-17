
undefined4 * FUN_6f573c40(void)

{
  undefined4 *puVar1;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f910da1;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  FUN_6f57c500(DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
  puVar1 = (undefined4 *)FUN_6f04d150(0,s___AVCAbilityBuildQueue___6fb8fae8,0xfffffffe);
  local_8 = 0;
  if (puVar1 != (undefined4 *)0x0) {
    FUN_6f3cb090();
    *puVar1 = CAbilityBuildQueue::vftable;
    puVar1[0x25] = 0;
    puVar1[0x26] = 0;
  }
  ExceptionList = local_10;
  return puVar1;
}

