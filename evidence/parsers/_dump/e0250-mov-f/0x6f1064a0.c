
int FUN_6f1064a0(int param_1)

{
  int iVar1;
  int in_ECX;
  
  iVar1 = in_ECX + 0xbc;
  if ((*(uint *)(param_1 + 0x14) & 0x80000000) != 0) {
    iVar1 = in_ECX + 0x110;
  }
  return iVar1;
}

