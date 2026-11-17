
void FUN_6f414cb0(int *param_1)

{
  int *piVar1;
  int *piVar2;
  int *piVar3;
  int iVar4;
  int in_ECX;
  int *piVar5;
  undefined4 local_1c;
  undefined4 local_18;
  undefined4 local_14;
  undefined4 local_10;
  
  FUN_6f3e4450();
  piVar3 = param_1;
  if (param_1 != (int *)0x0) {
    FUN_6f634dd0();
    (**(code **)(*piVar3 + 0x1c))();
    iVar4 = FUN_6f02fbf0();
    piVar5 = piVar3;
    if (iVar4 != 0) goto LAB_6f414ce8;
  }
  piVar5 = (int *)0x0;
LAB_6f414ce8:
  piVar2 = *(int **)(in_ECX + 0x24);
  if (piVar2 != piVar5) {
    if (piVar2 != (int *)0x0) {
      piVar1 = piVar2 + 1;
      *piVar1 = *piVar1 + -1;
      if (*piVar1 == 0) {
        (**(code **)*piVar2)();
      }
    }
    if ((piVar5 != (int *)0x0) && (piVar3 != (int *)0x0)) {
      piVar3[1] = piVar3[1] + 1;
    }
    *(int **)(in_ECX + 0x24) = piVar5;
  }
  FUN_6f685560(piVar3);
  (*(code *)**(undefined4 **)(in_ECX + 0x28))(&param_1,1);
  (*(code *)**(undefined4 **)(in_ECX + 0x30))(&param_1,1);
  *(undefined4 *)(in_ECX + 0x38) = local_1c;
  *(undefined4 *)(in_ECX + 0x3c) = local_18;
  *(undefined4 *)(in_ECX + 0x40) = local_14;
  *(undefined4 *)(in_ECX + 0x44) = local_10;
  iVar4 = FUN_6f46f440(0x41676d62,1,0,1,1);
  if (iVar4 != 0) {
    FUN_6f6356a0(in_ECX,1);
  }
  FUN_6f635580(in_ECX,1);
  FUN_6f672a90(in_ECX,1);
  return;
}

