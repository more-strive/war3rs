
void FUN_6f1c1cb0(undefined4 param_1,undefined4 param_2)

{
  int *piVar1;
  int iVar2;
  int in_ECX;
  int in_EDX;
  
  FUN_6f27cc30();
  iVar2 = FUN_6f04efb0();
  if (*(int *)(*(int *)(iVar2 + 0x10) + 0x18) != 0) {
    FUN_6f1c1f20(param_1,param_2);
  }
  iVar2 = FUN_6f04efb0();
  piVar1 = *(int **)(*(int *)(iVar2 + 0x10) + 0x18);
  if (piVar1 != (int *)0x0) {
    (**(code **)(*piVar1 + 8))(1);
  }
  *(undefined4 *)(*(int *)(iVar2 + 0x10) + 0x18) = 0;
  DAT_6fbe4238 = 0;
  if (in_EDX != 0) {
    FUN_6f02f1f0();
    FUN_6f02fb10();
    if (in_ECX != 0) {
      FUN_6f1c9460();
    }
  }
  return;
}

