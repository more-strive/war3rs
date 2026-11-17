
void FUN_6f40e250(int param_1)

{
  int *piVar1;
  int in_ECX;
  
  piVar1 = *(int **)(in_ECX + 0x30);
  if (param_1 != 0) {
    if (piVar1 == (int *)0x0) {
      piVar1 = (int *)FUN_6f038ae0();
    }
    (**(code **)(*piVar1 + 8))(0xd0161,0xd0161);
    piVar1 = *(int **)(in_ECX + 0x30);
    if (piVar1 == (int *)0x0) {
      piVar1 = (int *)FUN_6f038ae0();
    }
    (**(code **)(*piVar1 + 8))(0xd0144,0xd0144);
    FUN_6f3e4860();
    return;
  }
  if (piVar1 == (int *)0x0) {
    FUN_6f038ae0();
  }
  FUN_6f056e00(0xd0161,in_ECX);
  if (*(int *)(in_ECX + 0x30) == 0) {
    FUN_6f038ae0();
  }
  FUN_6f056e00(0xd0144,in_ECX);
  FUN_6f3e4860();
  return;
}

