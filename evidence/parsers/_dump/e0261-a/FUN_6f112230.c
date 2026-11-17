
int FUN_6f112230(undefined4 param_1,undefined4 param_2,undefined4 param_3)

{
  int iVar1;
  int in_ECX;
  
  if ((*(uint *)(in_ECX + 0x88) & 0x100000) != 0) {
    return 0x100000;
  }
  if (*(int *)(in_ECX + 0x94) != 0) {
    *(int *)(in_ECX + 0x94) = *(int *)(in_ECX + 0x94) + -1;
    return 1;
  }
  FUN_6f114c20(param_3);
  if ((*(int *)(in_ECX + 0xa4) != 0) && (*(int *)(*(int *)(in_ECX + 0xa4) + 0x38) == -1)) {
    *(undefined4 *)(in_ECX + 0xa4) = 0;
  }
  iVar1 = FUN_6f1122b0(param_1);
  if (iVar1 == 0) {
    iVar1 = FUN_6f1123b0(param_1,param_2);
  }
  return iVar1;
}

