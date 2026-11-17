
undefined4 FUN_6f216530(int *param_1,undefined4 *param_2)

{
  uint uVar1;
  undefined4 uVar2;
  int iVar3;
  
  uVar2 = (**(code **)(*param_1 + 100))();
  uVar1 = param_2[1];
  iVar3 = FUN_6f680620(*param_2,uVar2,param_2[7],param_2 + 8,param_2 + 9);
  if ((iVar3 == 0) || (iVar3 == 0xdc)) {
    param_2[10] = 1;
    if ((uVar1 & 4) == 0) {
      FUN_6f673990(param_2[7],param_2 + 8,param_2 + 9,param_2[3]);
      FUN_6f2161b0();
      return 1;
    }
    FUN_6f67e640(param_2[7],0,param_2 + 8,param_2 + 9,param_2[3],param_2[4]);
    FUN_6f2161b0();
  }
  else {
    if (param_2[3] != 0) {
      FUN_6f773490(param_1 + 0x59);
    }
    if (param_2[4] != 0) {
      FUN_6f773490(param_1 + 0x59);
      return 1;
    }
  }
  return 1;
}

