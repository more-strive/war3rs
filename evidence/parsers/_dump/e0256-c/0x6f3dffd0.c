
int FUN_6f3dffd0(int param_1,undefined4 param_2,undefined4 param_3)

{
  int iVar1;
  int *piVar2;
  undefined4 uVar3;
  int *in_ECX;
  
  iVar1 = FUN_6f3df550(param_1,param_2,param_3);
  if ((iVar1 == 0) || (iVar1 == 2)) {
    if ((param_1 != 0xd000a) && (param_1 != 0xd0008)) {
      piVar2 = (int *)in_ECX[0xc];
      if (piVar2 == (int *)0x0) {
        piVar2 = (int *)FUN_6f038ae0();
      }
      uVar3 = (**(code **)(*piVar2 + 0xec))();
      iVar1 = FUN_6f1cce70(uVar3,param_2);
      if (iVar1 == 0) {
        return 0xdd;
      }
      iVar1 = FUN_6f4004d0();
      if (iVar1 == 0) {
        return 0xdd;
      }
      iVar1 = (**(code **)(*in_ECX + 0x33c))(param_1);
      if (iVar1 == 0) {
        return 0xdd;
      }
      if (in_ECX[in_ECX[0x28] + 0x28] != 0) {
        return 0x20;
      }
      iVar1 = FUN_6f6ace60();
      if (iVar1 != 0) {
        iVar1 = FUN_6f3e1c30(param_1,param_2);
        return iVar1;
      }
      iVar1 = FUN_6f66ec30();
      if (iVar1 != 0) {
        iVar1 = FUN_6f3e1ff0(param_1,param_2);
        return iVar1;
      }
    }
    iVar1 = 0;
  }
  return iVar1;
}

