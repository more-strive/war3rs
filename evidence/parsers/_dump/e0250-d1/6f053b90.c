
void FUN_6f053b90(void)

{
  int iVar1;
  byte bVar2;
  uint *in_ECX;
  uint in_EDX;
  int iVar3;
  uint uVar4;
  
  if (in_EDX == 0) {
    *in_ECX = 0;
    return;
  }
  iVar3 = (in_EDX ^ (int)in_EDX >> 0x1f) - ((int)in_EDX >> 0x1f);
  iVar1 = FUN_6f052b50();
  bVar2 = (byte)(iVar1 + -8);
  if (iVar1 + -8 < 0) {
    uVar4 = iVar3 >> (-bVar2 & 0x1f);
  }
  else {
    uVar4 = iVar3 << (bVar2 & 0x1f);
  }
  *in_ECX = (0x9e - iVar1) * 0x800000 | uVar4 & 0x7fffff | in_EDX & 0x80000000;
  return;
}

