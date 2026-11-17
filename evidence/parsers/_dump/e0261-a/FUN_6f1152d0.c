
void FUN_6f1152d0(undefined4 *param_1,int param_2)

{
  int in_ECX;
  
  FUN_6f114e90(0xffffffff,1,0,1);
  *(undefined4 *)(in_ECX + 0x24) = *param_1;
  *(undefined4 *)(in_ECX + 0x28) = param_1[1];
  *(undefined4 *)(in_ECX + 0x1c) = *param_1;
  *(undefined4 *)(in_ECX + 0x20) = param_1[1];
  if (param_2 != 0) {
    *(undefined4 *)(in_ECX + 0x2c) = *param_1;
    *(undefined4 *)(in_ECX + 0x30) = param_1[1];
  }
  return;
}

