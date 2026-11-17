
void FUN_6f4053d0(void)

{
  int in_ECX;
  
  if ((*(uint *)(in_ECX + 0x20) & 0x1800) != 0) {
    *(uint *)(in_ECX + 0x20) = *(uint *)(in_ECX + 0x20) & 0xffffe7ff;
    if (*(int *)(in_ECX + 0x30) == 0) {
      FUN_6f038ae0();
    }
    FUN_6f67bb60();
    FUN_6f40a130();
    return;
  }
  return;
}

