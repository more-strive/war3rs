
undefined4 FUN_6f0f5a10(undefined4 param_1,undefined4 *param_2,undefined2 param_3)

{
  undefined4 uVar1;
  int in_ECX;
  
  *(undefined4 *)(in_ECX + 0xa4) = *param_2;
  switch(param_3) {
  case 0:
    uVar1 = FUN_6f0f5ba0(param_1,0);
    return uVar1;
  case 1:
    uVar1 = FUN_6f0f5d90(param_1,0);
    return uVar1;
  case 2:
    uVar1 = FUN_6f0f60d0(param_1,0);
    return uVar1;
  case 3:
    uVar1 = FUN_6f0f6420(param_1,0);
    return uVar1;
  default:
    return 0;
  }
}

