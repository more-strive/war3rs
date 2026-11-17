
void FUN_6f41d900(void)

{
  int in_ECX;
  undefined4 local_8;
  
  if ((*(uint *)(in_ECX + 0x20) & 0x10000000) != 0) {
    local_8 = *(undefined4 *)(in_ECX + 0x70);
    FUN_6f4193c0(&local_8);
  }
  *(uint *)(in_ECX + 0x20) = *(uint *)(in_ECX + 0x20) & 0xefffffff;
  return;
}

