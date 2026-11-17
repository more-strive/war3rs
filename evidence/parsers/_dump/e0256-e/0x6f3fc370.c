
undefined4 FUN_6f3fc370(int param_1)

{
  int iVar1;
  int *piVar2;
  undefined4 uVar3;
  int in_ECX;
  
  if (param_1 != 0) {
    iVar1 = FUN_6f6ace60();
    if (iVar1 == 0) {
      return 0;
    }
    iVar1 = FUN_6f04efb0();
    if ((**(int **)(iVar1 + 0x10) == 0) || ((*(uint *)(**(int **)(iVar1 + 0x10) + 4) & 0x400) == 0))
    {
      piVar2 = *(int **)(in_ECX + 0x30);
      if (piVar2 == (int *)0x0) {
        piVar2 = (int *)FUN_6f038ae0();
      }
      (**(code **)(*piVar2 + 0xec))();
      FUN_6f668890();
      uVar3 = FUN_6f6ac3c0();
      uVar3 = FUN_6f248960(param_1,uVar3,0,0);
      return uVar3;
    }
  }
  return 1;
}

