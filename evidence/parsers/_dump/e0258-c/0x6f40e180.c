
void FUN_6f40e180(int param_1)

{
  int *piVar1;
  int in_ECX;
  
  FUN_6f40e2f0(param_1);
  piVar1 = *(int **)(in_ECX + 0x30);
  if (param_1 != 0) {
    if (piVar1 == (int *)0x0) {
      piVar1 = (int *)FUN_6f038ae0();
    }
    (**(code **)(*piVar1 + 8))(0xd0182,0xd0182);
    piVar1 = *(int **)(in_ECX + 0x30);
    if (piVar1 == (int *)0x0) {
      piVar1 = (int *)FUN_6f038ae0();
    }
    (**(code **)(*piVar1 + 8))(0xd0183,0xd0183);
    piVar1 = *(int **)(in_ECX + 0x30);
    if (piVar1 == (int *)0x0) {
      piVar1 = (int *)FUN_6f038ae0();
    }
    (**(code **)(*piVar1 + 8))(0xd0191,0xd0191);
    return;
  }
  if (piVar1 == (int *)0x0) {
    FUN_6f038ae0();
  }
  FUN_6f056e00(0xd0182,in_ECX);
  if (*(int *)(in_ECX + 0x30) == 0) {
    FUN_6f038ae0();
  }
  FUN_6f056e00(0xd0183,in_ECX);
  if (*(int *)(in_ECX + 0x30) == 0) {
    FUN_6f038ae0();
  }
  FUN_6f056e00(0xd0191,in_ECX);
  return;
}

