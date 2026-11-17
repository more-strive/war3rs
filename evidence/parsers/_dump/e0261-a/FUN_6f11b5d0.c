
void FUN_6f11b5d0(undefined4 param_1)

{
  int iVar1;
  float fVar2;
  undefined4 uVar3;
  short sVar4;
  int iVar5;
  int in_ECX;
  undefined4 local_18;
  int local_14;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f8b8da0;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  iVar5 = FUN_6f107740(DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
  iVar1 = *(int *)(in_ECX + 0x14);
  local_18 = *(undefined4 *)(*(int *)(iVar1 + 0xa8) + 0x9c);
  fVar2 = *(float *)(iVar1 + 0x90);
  if (DAT_6fb593f0 <= fVar2) {
    if (DAT_6fbb81d8 <= fVar2) {
      sVar4 = 3 - (ushort)(fVar2 < DAT_6fb59418);
    }
    else {
      sVar4 = 1;
    }
  }
  else {
    sVar4 = 0;
  }
  iVar1 = *(int *)(iVar1 + 0x98);
  if (iVar1 != 0) {
    *(int *)(iVar1 + 0x40) = *(int *)(iVar1 + 0x40) + 1;
  }
  uVar3 = *(undefined4 *)(iVar5 + 0xd4);
  *(undefined4 *)(iVar5 + 0xd4) = 1;
  local_8 = 1;
  local_14 = iVar1;
  FUN_6f0f5ad0(param_1,&local_18,sVar4);
  *(undefined4 *)(iVar5 + 0xd4) = uVar3;
  if (iVar1 != 0) {
    *(int *)(iVar1 + 0x40) = *(int *)(iVar1 + 0x40) + -1;
  }
  ExceptionList = local_10;
  return;
}

