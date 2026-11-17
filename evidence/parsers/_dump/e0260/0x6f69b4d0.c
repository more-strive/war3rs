
undefined4 FUN_6f69b4d0(void)

{
  int in_ECX;
  int *in_EDX;
  
  if (*(int *)(in_ECX + 0x1fc) == 0x10) {
    if ((in_EDX[1] != 0) || (*in_EDX != 0)) {
      FUN_6f773200(in_ECX + 0x164);
    }
    if (in_EDX[4] != 0) goto LAB_6f69b566;
  }
  else if ((((*(uint *)(in_ECX + 0x5c) & 0x20000000) == 0) || (0 < *(int *)(in_ECX + 0x200))) ||
          (in_EDX[6] == 0)) {
    if (*in_EDX != 0) {
      FUN_6f773200(in_ECX + 0x164);
    }
  }
  else {
    if ((in_EDX[2] != 0) || (*in_EDX != 0)) {
      FUN_6f773200(in_ECX + 0x164);
    }
    if (in_EDX[5] != 0) {
      FUN_6f773200(in_ECX + 0x164);
      return 1;
    }
  }
  if (in_EDX[3] == 0) {
    return 1;
  }
LAB_6f69b566:
  FUN_6f773200(in_ECX + 0x164);
  return 1;
}

