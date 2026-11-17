
void FUN_6f059160(void)

{
  int iVar1;
  int *piVar2;
  undefined4 uVar3;
  
  uVar3 = 0x40060064;
  FUN_6f058990(0x40060064);
  iVar1 = FUN_6f0566d0(uVar3);
  if (iVar1 == 0) {
    uVar3 = FUN_6f058990(0);
    FUN_6f057a90(uVar3,iVar1);
  }
  piVar2 = (int *)FUN_6f058990();
  (**(code **)(*piVar2 + 8))(0x40060064,0x40060064);
  return;
}

