
void FUN_6f4146b0(int param_1)

{
  int in_ECX;
  
  if ((*(int *)(in_ECX + 0x180) != *(int *)(param_1 + 0xc)) ||
     (*(int *)(in_ECX + 0x184) != *(int *)(param_1 + 0x10))) {
    *(undefined4 *)(in_ECX + 0x1bc) = 0xffffffff;
    *(undefined4 *)(in_ECX + 0x1b8) = 0xffffffff;
  }
  FUN_6f414620();
  return;
}

