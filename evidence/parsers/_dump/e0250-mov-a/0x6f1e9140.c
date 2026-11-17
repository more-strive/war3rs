
undefined4 FUN_6f1e9140(undefined4 param_1,undefined4 param_2,undefined4 param_3,undefined4 param_4)

{
  int *piVar1;
  int iVar2;
  undefined4 uVar3;
  int iVar4;
  undefined4 uVar5;
  undefined4 uVar6;
  
  piVar1 = (int *)FUN_6f1d1550();
  iVar2 = FUN_6f1d17d0();
  if ((piVar1 == (int *)0x0) || (iVar2 == 0)) {
    return 0;
  }
  uVar3 = (**(code **)(*piVar1 + 100))();
  iVar4 = FUN_6f6806d0(param_2,uVar3,0,param_3,param_4,iVar2);
  if ((iVar4 != 0) && (iVar4 != 0xdc)) {
    return 0;
  }
  uVar6 = 1;
  uVar5 = 1;
  uVar3 = FUN_6f67e540(0,0,iVar2,param_3,param_4,0,0);
  FUN_6f662bf0(uVar3,uVar5,uVar6);
  return 1;
}

