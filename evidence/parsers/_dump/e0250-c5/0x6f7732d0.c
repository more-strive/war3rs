
void FUN_6f7732d0(void)

{
  int in_ECX;
  
  FUN_6f03b250(1);
  FUN_6f11a570(in_ECX);
  if (in_ECX != 0) {
    *(undefined4 *)(in_ECX + 8) = *(undefined4 *)(in_ECX + 0x14);
    *(undefined4 *)(in_ECX + 0xc) = *(undefined4 *)(in_ECX + 0x18);
  }
  return;
}

