
uint FUN_6f23e5e0(byte param_1)

{
  int in_ECX;
  
  return *(uint *)(in_ECX + 0x2cc) & 1 << (param_1 & 0x1f);
}

