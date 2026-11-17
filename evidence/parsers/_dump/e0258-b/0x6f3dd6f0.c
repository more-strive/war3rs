
void FUN_6f3dd6f0(void)

{
  int in_ECX;
  
  FUN_6f4053d0();
  if ((*(uint *)(in_ECX + 0x20) & 0x200) != 0) {
    *(uint *)(in_ECX + 0x20) = *(uint *)(in_ECX + 0x20) & 0xfffffdff;
    FUN_6f0434f0();
  }
  *(uint *)(in_ECX + 0x20) = *(uint *)(in_ECX + 0x20) & 0xbfffffff;
  return;
}

