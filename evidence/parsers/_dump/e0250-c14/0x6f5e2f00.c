
int FUN_6f5e2f00(int param_1,undefined4 param_2,undefined4 param_3,undefined4 param_4,
                undefined4 param_5)

{
  int iVar1;
  int *piVar2;
  undefined4 uVar3;
  int in_ECX;
  
  iVar1 = FUN_6f41dfa0(param_1,param_2,param_3,param_4,param_5);
  if (iVar1 == 0) {
    if (((param_1 != 0xd0003) && (param_1 != 0xd0002)) && (param_1 != 0xd000f)) {
      return 0;
    }
    piVar2 = *(int **)(in_ECX + 0x30);
    if (piVar2 == (int *)0x0) {
      piVar2 = (int *)FUN_6f038ae0();
    }
    uVar3 = (**(code **)(*piVar2 + 0xec))(param_2);
    iVar1 = FUN_6f1ccf30(uVar3,param_2);
    iVar1 = (-(uint)(iVar1 != 0) & 0xffffff23) + 0xdd;
  }
  return iVar1;
}

