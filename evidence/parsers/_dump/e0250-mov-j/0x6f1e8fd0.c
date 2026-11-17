
undefined4
FUN_6f1e8fd0(undefined4 param_1,undefined4 param_2,undefined4 param_3,undefined4 *param_4)

{
  int *piVar1;
  undefined4 uVar2;
  int iVar3;
  undefined4 uVar4;
  undefined4 uVar5;
  undefined4 local_8;
  
  piVar1 = (int *)FUN_6f1d1550();
  if (piVar1 == (int *)0x0) {
    return 0;
  }
  uVar2 = (**(code **)(*piVar1 + 100))();
  local_8 = *param_4;
  iVar3 = FUN_6f651920(&local_8,1,0,piVar1,uVar2,0,1,1,0,0,0,0,0,0);
  if ((iVar3 == 0) || (iVar3 == 0x45)) {
    iVar3 = FUN_6f680620(param_2,uVar2,0,param_3,param_4);
    if (iVar3 == 0) {
      uVar5 = 1;
      uVar4 = 1;
      uVar2 = FUN_6f673990(0,param_3,param_4,0);
      FUN_6f662bf0(uVar2,uVar4,uVar5);
      return 1;
    }
  }
  return 0;
}

