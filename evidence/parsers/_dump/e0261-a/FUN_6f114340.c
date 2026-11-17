
int FUN_6f114340(int param_1)

{
  int iVar1;
  uint uVar2;
  undefined4 *puVar3;
  undefined4 *puVar4;
  int iVar5;
  int in_ECX;
  int iVar6;
  undefined4 local_34;
  undefined4 local_30;
  int local_24;
  int local_20;
  undefined4 local_1c;
  int local_18;
  int local_14;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  puStack_c = &LAB_6f8b8d38;
  local_10 = ExceptionList;
  uVar2 = DAT_6fb6a774 ^ (uint)&stack0xfffffffc;
  ExceptionList = &local_10;
  iVar1 = *(int *)(in_ECX + 0xa0);
  if (iVar1 != 0) {
    *(int *)(iVar1 + 0x40) = *(int *)(iVar1 + 0x40) + 1;
  }
  local_8 = 0;
  *(undefined4 *)(DAT_6fbc5fec + 0xa4) = *(undefined4 *)(in_ECX + 0x9c);
  iVar6 = *(int *)(in_ECX + 0x74) + -1;
  if (iVar6 != 0) {
    local_20 = param_1 + 4;
    local_24 = iVar1;
    local_14 = in_ECX;
    do {
      local_18 = *(int *)(local_14 + 0x40) + iVar6 * 8 + -8;
      puVar3 = (undefined4 *)FUN_6f0528b0(local_20);
      puVar4 = (undefined4 *)FUN_6f0528b0(param_1);
      local_34 = *puVar4;
      local_30 = *puVar3;
      FUN_6f1149d0(uVar2);
      iVar5 = FUN_6f115480(param_1,&local_34,local_1c);
      if (iVar5 == 0) goto LAB_6f114407;
      iVar6 = iVar6 + -1;
    } while (iVar6 != 0);
  }
  iVar6 = 0;
LAB_6f114407:
  if (iVar1 != 0) {
    *(int *)(iVar1 + 0x40) = *(int *)(iVar1 + 0x40) + -1;
  }
  ExceptionList = local_10;
  return iVar6;
}

