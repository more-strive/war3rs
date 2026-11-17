
undefined4 FUN_6f1e8950(undefined4 param_1,undefined4 param_2,undefined4 param_3)

{
  int *piVar1;
  int *piVar2;
  undefined4 uVar3;
  undefined4 uVar4;
  
  piVar1 = (int *)FUN_6f1d1550();
  if (piVar1 != (int *)0x0) {
    piVar2 = (int *)FUN_6f1d1550();
    if (piVar2 != (int *)0x0) {
      uVar4 = 1;
      uVar3 = (**(code **)(*piVar2 + 0xb8))(1);
      (**(code **)(*piVar1 + 0xb8))(param_3,uVar3);
      uVar3 = FUN_6f03e3a0(param_3,uVar3,uVar4);
      return uVar3;
    }
  }
  return 0;
}

