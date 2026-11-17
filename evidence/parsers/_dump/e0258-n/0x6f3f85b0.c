
undefined4 * FUN_6f3f85b0(void)

{
  int *piVar1;
  undefined4 uVar2;
  undefined4 *in_ECX;
  
  if ((*(byte *)(in_ECX + 8) & 0x80) == 0) {
    return (undefined4 *)0x0;
  }
  if ((in_ECX[0x61] & in_ECX[0x60]) == 0xffffffff) {
    uVar2 = 0;
  }
  else {
    uVar2 = FUN_6f044150();
  }
  FUN_6f1d3600(uVar2);
  if (in_ECX != (undefined4 *)0x0) {
    piVar1 = in_ECX + 1;
    *piVar1 = *piVar1 + -1;
    if (*piVar1 == 0) {
      (**(code **)*in_ECX)();
    }
  }
  return in_ECX;
}

