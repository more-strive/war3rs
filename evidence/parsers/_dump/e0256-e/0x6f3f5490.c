
undefined4 * FUN_6f3f5490(undefined4 param_1)

{
  uint uVar1;
  undefined4 *puVar2;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f8e7ef1;
  local_10 = ExceptionList;
  uVar1 = DAT_6fb6a774 ^ (uint)&stack0xfffffffc;
  ExceptionList = &local_10;
  puVar2 = (undefined4 *)FUN_6f04d150(param_1,s___AVCAbilityResearch___6fb8fb0c,0xfffffffe);
  local_8 = 0;
  if (puVar2 != (undefined4 *)0x0) {
    FUN_6f3cb090(uVar1);
    *puVar2 = CAbilityResearch::vftable;
    puVar2[0x25] = 0;
    puVar2[0x26] = 0;
  }
  ExceptionList = local_10;
  return puVar2;
}

