
int FUN_6f108da0(int param_1)

{
  int iVar1;
  int in_ECX;
  
  iVar1 = in_ECX + 0x14;
  if ((*(uint *)(param_1 + 0x14) & 0x80000000) != 0) {
    iVar1 = in_ECX + 0x68;
  }
  return iVar1;
}

