
void FUN_6f2ef870(void)

{
  int in_ECX;
  
  if (*(int *)(in_ECX + 0x20) != 0) {
    FUN_6f056e00(0x40060064,in_ECX);
    FUN_6f056e00(0x40060065,in_ECX);
    FUN_6f056e00(0x400500c8,in_ECX);
  }
  return;
}

