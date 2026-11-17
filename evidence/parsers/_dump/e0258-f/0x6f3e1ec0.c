
int FUN_6f3e1ec0(int *param_1,int param_2,int param_3)

{
  int *piVar1;
  int iVar2;
  uint uVar3;
  int *in_ECX;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f8e5bb8;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  iVar2 = (**(code **)(*in_ECX + 0x30c))(DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
  if (iVar2 != 0) {
    FUN_6f1d3600(param_1);
    local_8 = 0;
    if (((in_ECX == (int *)0x0) || (uVar3 = (**(code **)(*param_1 + 0x114))(), (uVar3 & 0x40) == 0))
       || ((param_2 == 0 && (iVar2 = (**(code **)(*param_1 + 0x13c))(), iVar2 != 0)))) {
      iVar2 = 0xdd;
    }
    else {
      iVar2 = in_ECX[0x13];
      if (in_ECX[0xc] == 0) {
        FUN_6f038ae0();
      }
      iVar2 = FUN_6f654a10(param_1,iVar2);
      if (iVar2 == 0) {
        if ((param_3 == 0) && ((*(byte *)(in_ECX + 8) & 0x40) != 0)) {
          iVar2 = 0x2e;
        }
        else {
          iVar2 = 0;
        }
      }
    }
    local_8 = 0xffffffff;
    if (in_ECX != (int *)0x0) {
      piVar1 = in_ECX + 1;
      *piVar1 = *piVar1 + -1;
      if (*piVar1 == 0) {
        (**(code **)*in_ECX)();
      }
    }
    ExceptionList = local_10;
    return iVar2;
  }
  ExceptionList = local_10;
  return 0xdd;
}

