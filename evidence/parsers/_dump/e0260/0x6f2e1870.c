
void FUN_6f2e1870(void)

{
  int *piVar1;
  int in_ECX;
  
  piVar1 = *(int **)(in_ECX + 0x20);
  if (piVar1 != (int *)0x0) {
    (**(code **)(*piVar1 + 8))(0x40060064,0x40060064);
    (**(code **)(*piVar1 + 8))(0x40060065,0x40060065);
    (**(code **)(*piVar1 + 8))(0x400500c8,0x400500c8);
  }
  return;
}

