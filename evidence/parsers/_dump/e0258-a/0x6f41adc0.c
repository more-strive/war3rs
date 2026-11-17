
void thunk_FUN_6f3e7dd0(void)

{
  int in_ECX;
  
  if ((*(byte *)(in_ECX + 0x20) & 1) != 0) {
    *(uint *)(in_ECX + 0x20) = *(uint *)(in_ECX + 0x20) & 0xfffffffe;
    if (*(int *)(in_ECX + 0x30) == 0) {
      FUN_6f038ae0();
    }
    FUN_6f6765f0();
    return;
  }
  return;
}

