
void FUN_6f11e4f0(int param_1,int param_2,int param_3)

{
  int in_ECX;
  
  if (param_1 != 0) {
    if (param_2 != 0) {
      FUN_6f11e060();
    }
    if (param_3 != 0) {
      FUN_6f11e040();
    }
    if (param_1 != 0) {
      *(uint *)(in_ECX + 0x30) = *(uint *)(in_ECX + 0x30) | 2;
      return;
    }
  }
  *(uint *)(in_ECX + 0x30) = *(uint *)(in_ECX + 0x30) & 0xfffffffd;
  return;
}

