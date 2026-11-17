
void FUN_6f11a450(int param_1)

{
  int in_ECX;
  
  if (param_1 != 0) {
    *(uint *)(in_ECX + 0x100) = *(uint *)(in_ECX + 0x100) | 0x200;
    return;
  }
  *(uint *)(in_ECX + 0x100) = *(uint *)(in_ECX + 0x100) & 0xfffffdff;
  return;
}

