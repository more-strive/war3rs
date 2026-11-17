
void FUN_6f36d5c0(int param_1)

{
  int iVar1;
  int in_ECX;
  undefined4 local_c;
  undefined4 local_8;
  
  if (param_1 != 0) {
    local_c = DAT_6fbb9e04;
    local_8 = DAT_6fbb9e08;
    iVar1 = FUN_6f0bd460(&local_c);
    if (iVar1 != 0) {
      *(undefined4 *)(in_ECX + 0x248) = 1;
      return;
    }
  }
  *(undefined4 *)(in_ECX + 0x248) = 0;
  return;
}

