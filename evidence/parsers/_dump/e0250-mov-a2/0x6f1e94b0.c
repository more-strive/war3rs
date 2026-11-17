
undefined4
FUN_6f1e94b0(int *param_1,undefined4 param_2,undefined4 param_3,undefined4 param_4,
            undefined4 param_5,undefined4 param_6)

{
  int iVar1;
  uint uVar2;
  undefined4 uVar3;
  undefined4 uVar4;
  undefined4 uVar5;
  
  iVar1 = FUN_6f34f3a0();
  if ((iVar1 == 0) || (*(int *)(iVar1 + 0x3c8) == 0)) {
    return 0;
  }
  uVar2 = FUN_6f399290(param_4);
  if (uVar2 == 0) {
    iVar1 = FUN_6f680620(param_4,param_2,param_3,param_5,param_6);
    if ((iVar1 == 0) || (iVar1 == 0xdc)) {
      uVar3 = 1;
      uVar5 = 1;
      uVar4 = FUN_6f67e640(param_3,0,param_5,param_6,0,0);
      FUN_6f662bf0(uVar4,uVar5,uVar3);
    }
  }
  else if ((uVar2 & 2) == 0) {
    if ((uVar2 & 8) != 0) {
      uVar4 = (**(code **)(*param_1 + 100))();
      FUN_6f680620(param_4,uVar4,param_3,param_5,param_6);
      iVar1 = FUN_6f1f1930();
      if (iVar1 != 0) {
        uVar3 = 1;
        uVar5 = 1;
        uVar4 = FUN_6f673990(param_3,param_5,param_6,0);
        FUN_6f662bf0(uVar4,uVar5,uVar3);
        return 0;
      }
    }
  }
  else {
    iVar1 = FUN_6f680620(param_4,param_2,param_3,param_5,param_6);
    if ((iVar1 == 0) || (iVar1 == 0xdc)) {
      uVar5 = 1;
      uVar4 = 1;
      if ((uVar2 & 4) == 0) {
        uVar3 = FUN_6f673990(param_3,param_5,param_6,0);
        FUN_6f662bf0(uVar3,uVar4,uVar5);
        return 1;
      }
      uVar3 = FUN_6f67e640(param_3,0,param_5,param_6,0,0);
      FUN_6f662bf0(uVar3,uVar4,uVar5);
      return 1;
    }
  }
  return 0;
}

