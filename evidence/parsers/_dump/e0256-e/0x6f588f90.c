
void FUN_6f588f90(int param_1)

{
  undefined4 uVar1;
  int iVar2;
  int *in_ECX;
  int iVar3;
  
  uVar1 = FUN_6f1c3330(*(undefined4 *)(param_1 + 0x10));
  iVar3 = 7;
  do {
    iVar3 = iVar3 + -1;
    iVar2 = (**(code **)(*in_ECX + 0x32c))(iVar3);
    if (iVar2 != 0) {
      (**(code **)(*in_ECX + 0x330))(iVar3,0,uVar1);
    }
  } while (iVar3 != 0);
  return;
}

