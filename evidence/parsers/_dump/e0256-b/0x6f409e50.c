
void FUN_6f409e50(void)

{
  int in_ECX;
  
  *(uint *)(in_ECX + 0x20) = *(uint *)(in_ECX + 0x20) & 0xefffffff;
  if (*(int *)(in_ECX + 0x90) != 0) {
    *(uint *)(in_ECX + 0x20) = *(uint *)(in_ECX + 0x20) | 0x10000000;
    FUN_6f419c20();
    return;
  }
  return;
}

