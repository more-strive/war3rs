
void FUN_6f1e0f00(void)

{
  int *piVar1;
  char *pcVar2;
  int iVar3;
  char local_38 [4];
  undefined **local_34;
  undefined4 local_30;
  undefined4 local_2c;
  undefined4 local_28;
  int local_24;
  uint local_14;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f8c0618;
  local_10 = ExceptionList;
  local_14 = DAT_6fb6a774 ^ (uint)&stack0xfffffffc;
  ExceptionList = &local_10;
  piVar1 = (int *)FUN_6f34f3a0(local_14);
  pcVar2 = (char *)FUN_6f0516f0();
  if ((pcVar2 != (char *)0x0) && (*pcVar2 != '\0')) {
    local_38[1] = 0;
    local_38[0] = *pcVar2;
    Ordinal_510(local_38);
    iVar3 = (int)local_38[0];
    if (((0x2f < iVar3) && (iVar3 < 0x3a)) || (iVar3 - 0x41U < 0x1a)) {
      local_30 = 0;
      local_28 = 0;
      local_34 = CKeyEvent::vftable;
      local_2c = 0x40060064;
      local_8 = 0;
      local_24 = iVar3;
      (**(code **)(*piVar1 + 0xc))(&local_34);
    }
  }
  ExceptionList = local_10;
  FUN_6f771125();
  return;
}

