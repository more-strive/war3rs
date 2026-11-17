
undefined4 FUN_6f1cce70(undefined4 param_1,byte param_2)

{
  uint uVar1;
  int in_ECX;
  uint uVar2;
  
  FUN_6f1c3330(param_1);
  FUN_6f23de10();
  uVar2 = 1 << (param_2 & 0x1f);
  uVar1 = FUN_6f039860();
  if ((uVar2 & uVar1) == 0) {
    FUN_6f23de10();
    uVar1 = FUN_6f039860();
    if (((uVar2 & uVar1) == 0) || ((*(uint *)(*(int *)(in_ECX + 0x30) + 0x38) & 0x10000) == 0)) {
      return 0;
    }
  }
  return 1;
}

