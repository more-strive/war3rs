
undefined4 FUN_6f3fc090(undefined4 *param_1)

{
  int iVar1;
  int iVar2;
  undefined4 uVar3;
  int *in_ECX;
  int local_8;
  
  iVar1 = FUN_6f037350();
  if (iVar1 != 0) {
    iVar2 = 0;
    if (*(int *)(iVar1 + 0xc) == 0x2b61676c) {
      iVar2 = iVar1;
    }
    if ((iVar2 != 0) && (*(int *)(iVar2 + 0x20) == 0)) {
      iVar1 = (**(code **)(*in_ECX + 0x1e0))();
      if ((iVar1 != 0) ||
         ((iVar1 = (**(code **)(*in_ECX + 0x1e4))(), iVar1 != 0 || (in_ECX[0x15] == 0)))) {
        return 1;
      }
      if (in_ECX[0xc] == 0) {
        FUN_6f038ae0();
      }
      FUN_6f668890();
      iVar1 = FUN_6f02a380(0);
      if (iVar1 == 0) {
        iVar1 = (**(code **)(*in_ECX + 0x1c))();
      }
      else {
        iVar1 = in_ECX[0xd];
      }
      iVar2 = FUN_6f23d8f0(iVar1);
      local_8 = 0;
      iVar1 = FUN_6f2487c0(iVar1,0,&local_8,*(undefined4 *)(in_ECX[0x15] + 0x28));
      uVar3 = 1;
      if ((*(byte *)(in_ECX + 8) & 0x10) == 0) {
        iVar1 = 1;
      }
      if (param_1 != (undefined4 *)0x0) {
        if ((iVar2 == 0) || (local_8 == 0)) {
          uVar3 = 0;
        }
        *param_1 = uVar3;
      }
      if (iVar2 == 0) {
        return 0;
      }
      if (iVar1 != 0) {
        return 1;
      }
      if (local_8 == 0) {
        return 0;
      }
      iVar1 = FUN_6f1db000();
      if (iVar1 == 0) {
        return 0;
      }
      return 1;
    }
  }
  return 0;
}

