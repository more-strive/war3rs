
uint FUN_6f114090(void)

{
  uint uVar1;
  int *in_ECX;
  int *in_EDX;
  
  uVar1 = 0;
  if (*in_EDX < *in_ECX) {
    uVar1 = 8;
  }
  else if (*in_ECX < *in_EDX) {
    uVar1 = 2;
  }
  if (in_ECX[1] <= in_EDX[1]) {
    if (in_ECX[1] < in_EDX[1]) {
      uVar1 = uVar1 | 4;
    }
    return uVar1;
  }
  return uVar1 | 1;
}

