
undefined4 FUN_6f39fc00(int param_1)

{
  uint uVar1;
  undefined4 uVar2;
  int in_ECX;
  
  uVar1 = *(uint *)(param_1 + 8);
  if (0x40060063 < uVar1) {
    if (uVar1 < 0x40060066) {
      if (*(int *)(param_1 + 0x10) == 0x200) {
        FUN_6f392060(0);
      }
    }
    else if ((((uVar1 == 0x40060067) && (*(int *)(in_ECX + 0x1dc) != 0)) &&
             (*(int *)(param_1 + 0x10) != 0x60)) && (*(int *)(param_1 + 0x10) != 0x7e)) {
                    /* WARNING: Could not recover jumptable at 0x6f39fc40. Too many branches */
                    /* WARNING: Treating indirect jump as call */
      uVar2 = (**(code **)(**(int **)(in_ECX + 0x1e0) + 0x50))();
      return uVar2;
    }
  }
  return 0;
}

