
void FUN_6f3bcd60(int param_1,int param_2,int param_3,undefined4 param_4)

{
  int *piVar1;
  int iVar2;
  int in_ECX;
  
  if ((*(uint *)(param_3 + 0x5c) & 0x100) == 0) {
    piVar1 = *(int **)(*(int *)(*(int *)(*(int *)(in_ECX + 0x130) + 0x154) + 8 + param_2 * 0x10) +
                      param_1 * 4);
    FUN_6f3bcdd0(param_3,param_4);
    piVar1[0x24] = 1;
    (**(code **)(*piVar1 + 0x68))();
    iVar2 = FUN_6f34f3a0();
    FUN_6f0bb4e0(*(undefined4 *)(*(int *)(iVar2 + 0x3c4) + 0x124));
  }
  return;
}

