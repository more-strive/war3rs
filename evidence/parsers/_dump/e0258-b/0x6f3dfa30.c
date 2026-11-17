
undefined4 FUN_6f3dfa30(int param_1)

{
  undefined4 uVar1;
  int in_ECX;
  
  if ((param_1 != 0xd0031) && (param_1 != 0xd02b3)) {
    if ((param_1 != 0xd0034) && (param_1 != 0xd02b4)) {
      uVar1 = FUN_6f3df8d0();
      return uVar1;
    }
    uVar1 = 0xdd;
    if (*(int *)(in_ECX + 0x1c4) != 0) {
      uVar1 = 0;
    }
    return uVar1;
  }
  if ((*(int *)(in_ECX + 0x1c4) == 0) &&
     ((*(uint *)(in_ECX + 0x184) & *(uint *)(in_ECX + 0x180)) == 0xffffffff)) {
    return 0xdd;
  }
  return 0;
}

