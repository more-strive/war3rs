
void FUN_6f40e390(int param_1)

{
  int *piVar1;
  int in_ECX;
  
  piVar1 = *(int **)(in_ECX + 0x30);
  if (param_1 != 0) {
    if (piVar1 == (int *)0x0) {
      piVar1 = (int *)FUN_6f038ae0();
    }
    (**(code **)(*piVar1 + 8))(0xd0186,0xd0186);
    piVar1 = *(int **)(in_ECX + 0x30);
    if (piVar1 == (int *)0x0) {
      piVar1 = (int *)FUN_6f038ae0();
    }
    (**(code **)(*piVar1 + 8))(0xd0187,0xd0187);
    piVar1 = *(int **)(in_ECX + 0x30);
    if (piVar1 == (int *)0x0) {
      piVar1 = (int *)FUN_6f038ae0();
    }
    (**(code **)(*piVar1 + 8))(0xd0167,0xd0167);
    piVar1 = *(int **)(in_ECX + 0x30);
    if (piVar1 == (int *)0x0) {
      piVar1 = (int *)FUN_6f038ae0();
    }
    (**(code **)(*piVar1 + 8))(0xd0150,0xd0150);
    piVar1 = *(int **)(in_ECX + 0x30);
    if (piVar1 == (int *)0x0) {
      piVar1 = (int *)FUN_6f038ae0();
    }
    (**(code **)(*piVar1 + 8))(0xd0151,0xd0151);
    piVar1 = *(int **)(in_ECX + 0x30);
    if (piVar1 == (int *)0x0) {
      piVar1 = (int *)FUN_6f038ae0();
    }
    (**(code **)(*piVar1 + 8))(0xd0152,0xd0152);
    piVar1 = *(int **)(in_ECX + 0x30);
    if (piVar1 == (int *)0x0) {
      piVar1 = (int *)FUN_6f038ae0();
    }
    (**(code **)(*piVar1 + 8))(0xd01c5,0xd01c5);
    FUN_6f40e250(param_1);
    return;
  }
  if (piVar1 == (int *)0x0) {
    FUN_6f038ae0();
  }
  FUN_6f056e00(0xd0186,in_ECX);
  if (*(int *)(in_ECX + 0x30) == 0) {
    FUN_6f038ae0();
  }
  FUN_6f056e00(0xd0187,in_ECX);
  if (*(int *)(in_ECX + 0x30) == 0) {
    FUN_6f038ae0();
  }
  FUN_6f056e00(0xd0167,in_ECX);
  if (*(int *)(in_ECX + 0x30) == 0) {
    FUN_6f038ae0();
  }
  FUN_6f056e00(0xd0150,in_ECX);
  if (*(int *)(in_ECX + 0x30) == 0) {
    FUN_6f038ae0();
  }
  FUN_6f056e00(0xd0151,in_ECX);
  if (*(int *)(in_ECX + 0x30) == 0) {
    FUN_6f038ae0();
  }
  FUN_6f056e00(0xd0152,in_ECX);
  if (*(int *)(in_ECX + 0x30) == 0) {
    FUN_6f038ae0();
  }
  FUN_6f056e00(0xd01c5,in_ECX);
  FUN_6f40e250(0);
  return;
}

