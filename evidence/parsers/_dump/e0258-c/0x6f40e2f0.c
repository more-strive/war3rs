
void FUN_6f40e2f0(int param_1)

{
  int *piVar1;
  int in_ECX;
  
  FUN_6f40e390(param_1);
  piVar1 = *(int **)(in_ECX + 0x30);
  if (param_1 != 0) {
    if (piVar1 == (int *)0x0) {
      piVar1 = (int *)FUN_6f038ae0();
    }
    (**(code **)(*piVar1 + 8))(0xd0184,0xd0184);
    piVar1 = *(int **)(in_ECX + 0x30);
    if (piVar1 == (int *)0x0) {
      piVar1 = (int *)FUN_6f038ae0();
    }
    (**(code **)(*piVar1 + 8))(0xd0185,0xd0185);
    return;
  }
  if (piVar1 == (int *)0x0) {
    FUN_6f038ae0();
  }
  FUN_6f056e00(0xd0184,in_ECX);
  if (*(int *)(in_ECX + 0x30) == 0) {
    FUN_6f038ae0();
  }
  FUN_6f056e00(0xd0185,in_ECX);
  return;
}

