
void FUN_6f40a2a0(void)

{
  int in_ECX;
  
  FUN_6f40a190();
  if (0 < *(int *)(in_ECX + 0x48)) {
    *(uint *)(in_ECX + 0x20) = *(uint *)(in_ECX + 0x20) | 0x10000000;
    return;
  }
  *(uint *)(in_ECX + 0x20) = *(uint *)(in_ECX + 0x20) & 0xefffffff;
  return;
}

