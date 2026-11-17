
undefined4 FUN_6f1e96c0(undefined4 param_1,undefined4 param_2)

{
  int *piVar1;
  int iVar2;
  undefined4 uVar3;
  
  piVar1 = (int *)FUN_6f1d1550();
  iVar2 = FUN_6f1d17d0();
  if ((piVar1 != (int *)0x0) && (iVar2 != 0)) {
    uVar3 = (**(code **)(*piVar1 + 100))();
    uVar3 = FUN_6f1e9710(piVar1,uVar3,0,param_2,iVar2);
    return uVar3;
  }
  return 0;
}

