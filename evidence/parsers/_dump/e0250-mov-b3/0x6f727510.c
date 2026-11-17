
undefined4 FUN_6f727510(undefined4 param_1)

{
  uint uVar1;
  uint uVar2;
  undefined4 uVar3;
  int in_ECX;
  
  uVar2 = FUN_6f7231a0(param_1);
  if (uVar2 == 0xffffffff) {
    return 0;
  }
  uVar1 = *(int *)(in_ECX + 0xb4) + 1;
  uVar3 = FUN_6f727550(uVar2 % uVar1,uVar2 / uVar1);
  return uVar3;
}

