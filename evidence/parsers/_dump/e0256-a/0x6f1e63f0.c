
undefined4 FUN_6f1e63f0(void)

{
  int *piVar1;
  int iVar2;
  undefined4 uVar3;
  undefined4 *in_ECX;
  undefined4 uVar4;
  undefined4 uVar5;
  undefined4 uVar6;
  undefined4 uVar7;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f8c0af8;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  iVar2 = FUN_6f1d1550(DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
  if (iVar2 == 0) {
    ExceptionList = local_10;
    return 0;
  }
  uVar7 = 1;
  uVar6 = 1;
  uVar5 = 0;
  uVar4 = 0;
  uVar3 = FUN_6f3f8250(0,0,1,1);
  iVar2 = FUN_6f46f440(uVar3,uVar4,uVar5,uVar6,uVar7);
  if (iVar2 != 0) {
    uVar3 = FUN_6f3fa1f0();
    FUN_6f1d3600(uVar3);
    local_8 = 0;
    if ((in_ECX == (undefined4 *)0x0) || (iVar2 = FUN_6f037810(), iVar2 == 0)) {
      uVar3 = 0;
    }
    else {
      FUN_6f1c3200();
      uVar3 = FUN_6f2651d0(in_ECX,0);
    }
    local_8 = 0xffffffff;
    if (in_ECX != (undefined4 *)0x0) {
      piVar1 = in_ECX + 1;
      *piVar1 = *piVar1 + -1;
      if (*piVar1 == 0) {
        (**(code **)*in_ECX)();
      }
    }
    ExceptionList = local_10;
    return uVar3;
  }
  ExceptionList = local_10;
  return 0;
}

