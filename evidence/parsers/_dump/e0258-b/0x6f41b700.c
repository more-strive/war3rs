
void FUN_6f41b700(void)

{
  int in_ECX;
  
  *(uint *)(in_ECX + 0x20) = *(uint *)(in_ECX + 0x20) & 0xfffffbff;
  FUN_6f41b640();
  return;
}

