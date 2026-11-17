
void FUN_6f36d530(int *param_1)

{
  int *piVar1;
  int *piVar2;
  int iVar3;
  int in_ECX;
  int *piVar4;
  
  if (param_1 != (int *)0x0) {
    FUN_6f343180();
    (**(code **)(*param_1 + 0x1c))();
    iVar3 = FUN_6f02fbf0();
    piVar4 = param_1;
    if (iVar3 != 0) goto LAB_6f36d560;
  }
  piVar4 = (int *)0x0;
LAB_6f36d560:
  piVar2 = *(int **)(in_ECX + 0x19c);
  if (piVar2 != piVar4) {
    if (piVar2 != (int *)0x0) {
      piVar1 = piVar2 + 1;
      *piVar1 = *piVar1 + -1;
      if (*piVar1 == 0) {
        (**(code **)*piVar2)();
      }
    }
    if ((piVar4 != (int *)0x0) && (param_1 != (int *)0x0)) {
      param_1[1] = param_1[1] + 1;
    }
    *(int **)(in_ECX + 0x19c) = piVar4;
  }
  return;
}

